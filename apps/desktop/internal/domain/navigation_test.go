package domain

import (
	"reflect"
	"testing"
)

func TestBreadcrumbsKeepDeepestAdjacentName(t *testing.T) {
	for _, tc := range []struct {
		names []string
		want  []int
	}{
		{[]string{"Clients", "folio", "Folio", "folio", "Journal"}, []int{0, 3, 4}},
		{[]string{"acme", "web", "acme"}, []int{0, 1, 2}},
		{[]string{"folio", "FOLIO"}, []int{1}},
	} {
		if got := BreadcrumbIndices(tc.names); !reflect.DeepEqual(got, tc.want) {
			t.Fatalf("%v -> %v, want %v", tc.names, got, tc.want)
		}
	}
}
