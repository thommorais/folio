# Component inventory

Part of deliverable 4. The kit is on page `Components` in `folio-redesign.pen`, frame `Component Kit`: tokens in light and dark, the type scale, every component, the Bloom mapping table and a dark preview.

Checked against bloom source in `kid-a/packages/bloom` (0.3.6). folio pins 0.3.2, so confirm the gaps below still hold after an upgrade.

## Rules the kit follows

- Tokens are themed variables (`mode: light | dark`). One `theme` on a frame flips every screen inside it.
- Selected, hovered and highlighted states are a `dim` wash. Tabs sit in a dim track; the selected tab takes the canvas colour.
- The current sidebar item gets a hairline edge, not a fill.
- Status labels use bloom `labelTones`: a wash, foreground text in light, coloured text in dark.
- Secondary text is foreground at 60%, never a separate grey.
- Square corners everywhere except avatars, radios and the unread dot.
- The scrim is the canvas at 60% (80% in dark), not a dark overlay.

## Mapping

| Kit component | Bloom part | Gap |
| --- | --- | --- |
| `Sidebar` | `Sidebar.Root`, `Section`, `Heading`, `Item`, `Footer` | Collapsible project groups inside a section |
| `Sidebar Rail` | `Sidebar.Rail`, `RailItem` | |
| `Mobile Tab Bar` | `NavBar.Root`, `NavBar.Item` | |
| `Button` | `Button` tone `neutral`, `outline`, `ghost` | |
| `Icon Button` | `IconButton` tone `ghost` | |
| `Tab` | `ToggleGroup` for views; `Tabs` for record tabs | |
| `Status Badge`, `Wayfinder Chip`, `Tag Chip`, `Ref Chip` | `Chip.Root` with `labelTones`, `Chip.Tag` | Status tone map (six statuses) |
| `Status Icon`, `Priority Icon` | `Icon` with a lucide child | Glyph set per status and priority |
| `Kind Label` | `Chip.Root` neutral with an icon | Kind map (nine kinds) |
| `Filter Chip` | `ToggleGroup.Chip`, `Chip.Remove` | |
| `Kbd` | none | New: mono text in a hairline box |
| `Progress` | `Progress.Root`, `Indicator` tone `indigo` | Inline done/total label |
| `Avatar` | `Avatar.Root`, `Fallback` | |
| `Crumb`, ancestry strip | `Breadcrumbs.List`, `Item`, `Link`, `Separator` | Sibling menu on an item, depth chip |
| `Ticket Row` | `ListRow.Link` | Tree row: indent, disclosure, `aria-level`, roving focus |
| `Group Header` | `Collapsible.Trigger` | Sticky style |
| `Activity Row`, `Day Header` | `ListRow.Root` + `Collapsible`, `Divider` | Timeline row with a time column |
| `Inbox Row` | `ListRow.Link` | Unread dot |
| `Doc Row` | `ListRow.Link` | |
| `Now Tile` | `Stat` inside `Card.Root` | |
| `Property Row` | `DescriptionList.Term`, `Details` | Inline edit popover |
| `CLI Line` | none | New: mono command, copy button, toast |
| `Empty State` | `EmptyState.Root`, `Icon`, `Title`, `Description`, `Actions` | |
| `Skeleton Row` | `Skeleton` | |
| `Error Banner` | `Alert.Root` tone `coral` | |
| Command palette | `CommandPalette` | Query chips for `#tag`, `@who`, `is:`, `kind:` |
| Composer sheet | `Sheet.Content` side right, `Field`, `Textarea` | Markdown toolbar and `/` menu |
| Doc editor | `Markdown` for the read view | Markdown editor: toolbar, slash insert, autosave state |

Gaps to build, in order of how many screens need them: tree row, status and kind maps, CopyCommand, Kbd, timeline row, markdown editor, sidebar groups.
