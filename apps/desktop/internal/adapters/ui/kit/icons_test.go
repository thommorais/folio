package kit

import (
	"image/color"
	"strings"
	"testing"
)

func TestEveryIconIsEmbedded(t *testing.T) {
	names := []IconName{
		IconArchive, IconArrowUp, IconBell, IconBookOpen, IconChart, IconCheck, IconChevronDown, IconChevronLeft,
		IconChevronRight, IconClipboardList, IconCopy, IconEnter, IconEllipsis, IconEllipsisV, IconFileText,
		IconFilter, IconFolder, IconHouse, IconInbox, IconLink, IconListClear, IconListFilter, IconListSearch,
		IconListSort, IconListSortAsc, IconListSortDesc, IconList, IconLogOut, IconMonitor, IconMoon, IconNotebook, IconPlus,
		IconRefresh, IconSearch, IconSettings, IconSun, IconTicket, IconTimer, IconTrash, IconUsers, IconX,
	}
	for _, name := range names {
		if IconResource(name, color.Black) == nil {
			t.Errorf("icon %q missing", name)
		}
	}
}

func TestIconResourceRecolours(t *testing.T) {
	res := IconResource(IconSearch, color.NRGBA{R: 0x12, G: 0x34, B: 0x56, A: 0xFF})
	content := string(res.Content())
	if strings.Contains(content, "currentColor") || !strings.Contains(content, "#123456") {
		t.Fatalf("not recoloured: %s", content)
	}
	if again := IconResource(IconSearch, color.NRGBA{R: 0x12, G: 0x34, B: 0x56, A: 0xFF}); again != res {
		t.Fatal("cache miss for identical colour")
	}
}
