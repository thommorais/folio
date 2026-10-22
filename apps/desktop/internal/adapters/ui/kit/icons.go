package kit

import (
	"embed"
	"fmt"
	"image/color"
	"strings"
	"sync"

	"fyne.io/fyne/v2"
)

//go:embed assets/icons/*.svg
var iconFiles embed.FS

type IconName string

const (
	IconArchive        IconName = "archive"
	IconArchiveRestore IconName = "archive-restore"
	IconArrowUp        IconName = "arrow-up"
	IconBell           IconName = "bell"
	IconBookOpen       IconName = "book-open"
	IconChart          IconName = "chart-no-axes-column"
	IconCheck          IconName = "check"
	IconChevronDown    IconName = "chevron-down"
	IconChevronLeft    IconName = "chevron-left"
	IconChevronRight   IconName = "chevron-right"
	IconClipboardList  IconName = "clipboard-list"
	IconCopy           IconName = "copy"
	IconEnter          IconName = "corner-down-left"
	IconEllipsis       IconName = "ellipsis"
	IconEllipsisV      IconName = "ellipsis-vertical"
	IconFileText       IconName = "file-text"
	IconFilter         IconName = "list-filter"
	IconFolder         IconName = "folder"
	IconHouse          IconName = "house"
	IconInbox          IconName = "inbox"
	IconLink           IconName = "link-2"
	IconListClear      IconName = "list-clear"
	IconListFilter     IconName = "list-filter-lines"
	IconListSearch     IconName = "list-search"
	IconListSort       IconName = "list-sort"
	IconListSortAsc    IconName = "list-sort-asc"
	IconListSortDesc   IconName = "list-sort-desc"
	IconList           IconName = "list"
	IconLogOut         IconName = "log-out"
	IconMonitor        IconName = "monitor"
	IconMoon           IconName = "moon"
	IconNotebook       IconName = "notebook-pen"
	IconPlus           IconName = "plus"
	IconPencil         IconName = "pencil"
	IconRefresh        IconName = "refresh-cw"
	IconSearch         IconName = "search"
	IconSettings       IconName = "settings"
	IconSun            IconName = "sun"
	IconTicket         IconName = "ticket"
	IconTimer          IconName = "timer"
	IconTrash          IconName = "trash-2"
	IconUsers          IconName = "users"
	IconX              IconName = "x"
)

var iconCache sync.Map

func IconResource(name IconName, c color.Color) fyne.Resource {
	n := color.NRGBAModel.Convert(c).(color.NRGBA)
	hexColor := fmt.Sprintf("#%02x%02x%02x", n.R, n.G, n.B)
	key := fmt.Sprintf("%s-%s-%d.svg", name, hexColor[1:], n.A)
	if cached, ok := iconCache.Load(key); ok {
		return cached.(fyne.Resource)
	}

	raw, err := iconFiles.ReadFile("assets/icons/" + string(name) + ".svg")
	if err != nil {
		return nil
	}
	svg := strings.ReplaceAll(string(raw), "currentColor", hexColor)
	if n.A < 0xFF {
		svg = strings.Replace(svg, "<svg ", fmt.Sprintf(`<svg opacity="%.3f" `, float64(n.A)/255), 1)
	}

	res := fyne.NewStaticResource(key, []byte(svg))
	iconCache.Store(key, res)
	return res
}
