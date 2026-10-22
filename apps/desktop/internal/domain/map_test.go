package domain

import "testing"

func TestMapGraphRanksDependenciesAndDeduplicatesRelations(t *testing.T) {
	issues := []Issue{{ID: "m"}, {ID: "a", ParentID: "m", RelatedTo: []string{"b"}}, {ID: "b", ParentID: "m", DependsOn: []string{"a"}, RelatedTo: []string{"a"}}, {ID: "outside"}}
	graph := BuildMapGraph("m", issues)
	if len(graph.Nodes) != 3 {
		t.Fatal(graph)
	}
	ranks := map[string]int{}
	for _, n := range graph.Nodes {
		ranks[n.Issue.ID] = n.Rank
	}
	if ranks["b"] <= ranks["a"] {
		t.Fatal(ranks)
	}
	relations := 0
	for _, e := range graph.Edges {
		if e.Kind == "relates" {
			relations++
		}
		if e.Kind == "parent" && e.To == "b" {
			t.Fatal("redundant parent edge")
		}
	}
	if relations != 1 {
		t.Fatal(graph.Edges)
	}
	if len(BuildMapGraph("missing", issues).Nodes) != 0 {
		t.Fatal("missing root")
	}
}

func TestMapPartitionAndCycles(t *testing.T) {
	issues := []Issue{{ID: "open"}, {ID: "blocked", Blocked: true, Assignee: "u"}, {ID: "claimed", Assignee: "u"}, {ID: "done", Status: StatusDone, Blocked: true}, {ID: "cancelled", Status: StatusCancelled}}
	groups := PartitionMap(issues)
	if len(groups.Takeable) != 1 || len(groups.Blocked) != 1 || len(groups.Claimed) != 1 || len(groups.Decided) != 1 || len(groups.OutOfScope) != 1 {
		t.Fatal(groups)
	}
	graph := BuildMapGraph("a", []Issue{{ID: "a", ParentID: "b"}, {ID: "b", ParentID: "a"}})
	if len(graph.Nodes) != 2 {
		t.Fatal(graph)
	}
}

func TestMapFocusFollowsParentsUpwardAndDependenciesBothWays(t *testing.T) {
	edges := []MapEdge{{From: "m", To: "a", Kind: "parent"}, {From: "m", To: "b", Kind: "parent"}, {From: "a", To: "c", Kind: "blocks"}}
	reached := ConnectedMap(edges, "c")
	if !reached["a"] || !reached["m"] || reached["b"] {
		t.Fatal(reached)
	}
}
