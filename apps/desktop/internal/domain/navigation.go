package domain

import "strings"

func BreadcrumbIndices(names []string) []int {
	indices := []int{}
	for index, name := range names {
		if index+1 < len(names) && strings.EqualFold(name, names[index+1]) {
			continue
		}
		indices = append(indices, index)
	}
	return indices
}
