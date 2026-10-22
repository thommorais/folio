package domain

import "sort"

type MapPartition struct{ Takeable, Blocked, Claimed, Decided, OutOfScope []Issue }

func PartitionMap(issues []Issue) MapPartition {
	p := MapPartition{}
	ordered := SortIssues(issues, &Sort{Field: "created"})
	for _, i := range ordered {
		switch {
		case i.Status == StatusDone:
			p.Decided = append(p.Decided, i)
		case i.Status == StatusCancelled:
			p.OutOfScope = append(p.OutOfScope, i)
		case i.Blocked:
			p.Blocked = append(p.Blocked, i)
		case i.Assignee != "":
			p.Claimed = append(p.Claimed, i)
		default:
			p.Takeable = append(p.Takeable, i)
		}
	}
	return p
}

type MapEdge struct{ From, To, Kind string }
type MapNode struct {
	Issue       Issue
	Rank, Order int
}
type MapGraph struct {
	Nodes []MapNode
	Edges []MapEdge
}

func ConnectedMap(edges []MapEdge, focus string) map[string]bool {
	neighbours := map[string][]string{}
	for _, e := range edges {
		neighbours[e.To] = append(neighbours[e.To], e.From)
		if e.Kind != "parent" {
			neighbours[e.From] = append(neighbours[e.From], e.To)
		}
	}
	reached := map[string]bool{focus: true}
	queue := []string{focus}
	for len(queue) > 0 {
		id := queue[0]
		queue = queue[1:]
		for _, next := range neighbours[id] {
			if !reached[next] {
				reached[next] = true
				queue = append(queue, next)
			}
		}
	}
	return reached
}
func BuildMapGraph(root string, known []Issue) MapGraph {
	byID := map[string]Issue{}
	children := map[string][]Issue{}
	for _, i := range known {
		byID[i.ID] = i
		children[i.ParentID] = append(children[i.ParentID], i)
	}
	first, ok := byID[root]
	if !ok {
		return MapGraph{}
	}
	issues := []Issue{}
	seen := map[string]bool{}
	queue := []Issue{first}
	for len(queue) > 0 {
		i := queue[0]
		queue = queue[1:]
		if seen[i.ID] {
			continue
		}
		seen[i.ID] = true
		issues = append(issues, i)
		queue = append(queue, children[i.ID]...)
	}
	edges := []MapEdge{}
	drawn := map[string]bool{}
	for _, i := range issues {
		if seen[i.ParentID] {
			edges = append(edges, MapEdge{i.ParentID, i.ID, "parent"})
		}
		for _, id := range i.DependsOn {
			if seen[id] {
				edges = append(edges, MapEdge{id, i.ID, "blocks"})
			}
		}
		for _, id := range i.RelatedTo {
			if !seen[id] {
				continue
			}
			a, b := i.ID, id
			if a > b {
				a, b = b, a
			}
			key := a + "|" + b
			if !drawn[key] {
				drawn[key] = true
				edges = append(edges, MapEdge{i.ID, id, "relates"})
			}
		}
	}
	incoming := map[string][]string{}
	blocked := map[string]bool{}
	for _, e := range edges {
		if e.Kind != "relates" {
			incoming[e.To] = append(incoming[e.To], e.From)
		}
		if e.Kind == "blocks" {
			blocked[e.To] = true
		}
	}
	ranks := map[string]int{}
	onStack := map[string]bool{}
	var rankOf func(string) int
	rankOf = func(id string) int {
		if rank, ok := ranks[id]; ok {
			return rank
		}
		if onStack[id] {
			return 0
		}
		onStack[id] = true
		rank := 0
		for _, parent := range incoming[id] {
			rank = max(rank, rankOf(parent)+1)
		}
		delete(onStack, id)
		ranks[id] = rank
		return rank
	}
	for _, i := range issues {
		rankOf(i.ID)
	}
	positions := map[string]int{}
	for index, i := range issues {
		positions[i.ID] = index
	}
	barycentre := func(id string) float64 {
		above := incoming[id]
		if len(above) == 0 {
			return float64(positions[id])
		}
		sum := 0
		for _, parent := range above {
			sum += positions[parent]
		}
		return float64(sum) / float64(len(above))
	}
	byRank := map[int][]Issue{}
	maxRank := 0
	for _, i := range issues {
		rank := ranks[i.ID]
		byRank[rank] = append(byRank[rank], i)
		maxRank = max(rank, maxRank)
	}
	graph := MapGraph{}
	for rank := 0; rank <= maxRank; rank++ {
		bucket := byRank[rank]
		sort.SliceStable(bucket, func(i, j int) bool { return barycentre(bucket[i].ID) < barycentre(bucket[j].ID) })
		for order, i := range bucket {
			graph.Nodes = append(graph.Nodes, MapNode{i, rank, order})
		}
	}
	for _, e := range edges {
		if e.Kind == "parent" && blocked[e.To] {
			continue
		}
		graph.Edges = append(graph.Edges, e)
	}
	return graph
}
