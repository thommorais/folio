package ui

import (
	"context"
	"strconv"
	"strings"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/widget"

	"folio/desktop/internal/adapters/ui/kit"
	"folio/desktop/internal/domain"
)

type ticketActions struct {
	a         *App
	r         route
	data      ticketData
	visit     int
	busy      bool
	sharePlan domain.Plan
}

func (v *ticketActions) sheet(title string, content fyne.CanvasObject) *kit.Sheet {
	sheet := kit.ShowSheet(v.a.window.Canvas(), title, content, 480)
	content.Refresh()
	previous := v.a.stop
	v.a.stop = func() {
		sheet.Hide()
		if previous != nil {
			previous()
		}
	}
	return sheet
}

func (v *ticketActions) run(work func() error, done func()) {
	if v.busy || !v.a.current(v.visit) {
		return
	}
	v.busy = true
	async(v.a, func() (struct{}, error) { return struct{}{}, work() }, func(_ struct{}, err error) {
		v.busy = false
		if !v.a.current(v.visit) {
			return
		}
		if err != nil {
			if !v.a.handle(err) {
				v.a.showError(err)
			}
			return
		}
		done()
	})
}

func (v *ticketActions) reload() { v.a.navigate(v.r) }

func (v *ticketActions) status() fyne.CanvasObject {
	t := v.data.ticket
	if t.Status == domain.StatusCancelled || v.a.deps.Tickets == nil {
		return kit.Row(6, statusGlyph(t.Status), kit.NewText(statusLabel(t.Status), kit.TextSmall))
	}
	b := kit.NewButton(statusLabel(t.Status), nil)
	b.Variant, b.Sizing, b.Icon = kit.ButtonGhost, kit.ButtonSmall, kit.IconChevronDown
	b.OnTapped = func() {
		open := 0
		for _, child := range v.data.known {
			if child.ParentID == t.ID && !child.Status.Terminal() {
				open++
			}
		}
		var menu *kit.Menu
		var items []fyne.CanvasObject
		for _, status := range domain.IssueStatuses {
			reason := domain.StatusHold(t, status, open)
			item := kit.NewCheckItem(statusLabel(status), status == t.Status, nil)
			if reason != "" {
				item.Muted = true
				items = append(items, item, kit.Inset(kit.Symmetric(2, 8), actionHint(reason)))
				continue
			}
			item.OnTapped = func() {
				if v.busy {
					return
				}
				if status == t.Status {
					menu.Hide()
					return
				}
				apply := func() {
					v.run(func() error { return v.a.deps.Tickets.SetStatus(context.Background(), t, status, open) }, func() { menu.Hide(); v.reload() })
				}
				if status == domain.StatusCancelled {
					v.confirm(menu, "Cancel this issue? It cannot be reopened.", "Cancel issue", apply)
				} else {
					apply()
				}
			}
			items = append(items, item)
		}
		menu = kit.ShowMenu(v.a.window.Canvas(), b, 280, items...)
	}
	return kit.Row(6, container.NewCenter(statusGlyph(t.Status)), b)
}

func (v *ticketActions) confirm(menu *kit.Menu, message, action string, apply func()) {
	keep := kit.NewButton("Keep", func() {
		if !v.busy {
			menu.Hide()
		}
	})
	keep.Variant, keep.Sizing = kit.ButtonGhost, kit.ButtonSmall
	accept := kit.NewButton(action, apply)
	accept.Variant, accept.Sizing = kit.ButtonDestructive, kit.ButtonSmall
	menu.SetItems(kit.Inset(kit.Uniform(8), kit.Column(12, kit.NewWrappedText(message, kit.TextBody), kit.Row(8, kit.Spacer(), keep, accept))))
}

func (v *ticketActions) menu() fyne.CanvasObject {
	b := kit.NewIconButton(kit.IconEllipsis, nil)
	b.Variant = kit.ButtonGhost
	b.OnTapped = func() {
		var menu *kit.Menu
		t := v.data.ticket
		edit := kit.NewMenuItem("Edit", func() { menu.Hide(); v.edit() })
		items := []fyne.CanvasObject{edit}
		if t.Wayfinder == "grilling" && v.a.deps.Interviews != nil {
			items = append(items, kit.NewMenuItem("Interview", func() { menu.Hide(); target := v.r; target.section = "interview"; v.a.navigate(target) }))
		}
		share := kit.NewMenuItem("Share", func() { menu.Hide(); v.share() })
		label := "Archive"
		if t.Archived {
			label = "Restore"
		}
		archive := kit.NewMenuItem(label, func() {
			v.run(func() error { return v.a.deps.Tickets.ArchiveIssue(context.Background(), t.ID, !t.Archived) }, func() {
				menu.Hide()
				if t.Archived {
					v.reload()
				} else {
					v.a.navigate(v.r.withTicket(""))
				}
			})
		})
		remove := kit.NewMenuItem("Delete", func() {
			v.confirm(menu, "Delete this issue?", "Delete", func() {
				v.run(func() error { return v.a.deps.Tickets.DeleteIssue(context.Background(), t.ID) }, func() { menu.Hide(); v.a.navigate(v.r.withTicket("")) })
			})
		})
		items = append(items, share, archive, remove)
		menu = kit.ShowMenu(v.a.window.Canvas(), b, 220, items...)
	}
	return b
}

func formField(label string, input fyne.CanvasObject, hint string) fyne.CanvasObject {
	parts := []fyne.CanvasObject{kit.NewText(label, kit.TextSmall), input}
	if hint != "" {
		parts = append(parts, actionHint(hint))
	}
	return kit.Column(8, parts...)
}

func actionHint(text string) *kit.WrappedText {
	hint := kit.NewWrappedText(text, kit.TextSmall)
	hint.Color = kit.ColorDim
	return hint
}

func multiline(value string) *widget.Entry {
	e := widget.NewMultiLineEntry()
	e.Wrapping = fyne.TextWrapWord
	e.SetMinRowsVisible(8)
	e.SetText(value)
	return e
}

func (v *ticketActions) resolve() {
	answer := kit.NewInput("")
	detail := multiline("")
	errorText := kit.NewWrappedText("", kit.TextSmall)
	errorText.Color = kit.ColorDestructive
	resolve, ruleOut := kit.NewButton("Resolve", nil), kit.NewButton("Rule out of scope", nil)
	ruleOut.Variant = kit.ButtonGhost
	var sheet *kit.Sheet
	alive, saving := true, false
	update := func() {
		if saving || strings.TrimSpace(answer.Text) == "" {
			resolve.Disable()
			ruleOut.Disable()
		} else {
			resolve.Enable()
			ruleOut.Enable()
		}
	}
	submit := func(status domain.IssueStatus) {
		if saving || !alive || strings.TrimSpace(answer.Text) == "" {
			return
		}
		saving = true
		update()
		text, reasoning := answer.Text, detail.Text
		async(v.a, func() (struct{}, error) {
			return struct{}{}, v.a.deps.Tickets.Resolve(context.Background(), v.data.ticket, text, reasoning, status)
		}, func(_ struct{}, err error) {
			saving = false
			if !v.a.current(v.visit) {
				return
			}
			if err != nil {
				if !v.a.handle(err) && alive {
					errorText.Text = err.Error()
					errorText.Refresh()
					update()
				}
				return
			}
			sheet.Hide()
			v.reload()
		})
	}
	resolve.OnTapped = func() { submit(domain.StatusDone) }
	ruleOut.OnTapped = func() { submit(domain.StatusCancelled) }
	answer.OnChanged = func(string) { update() }
	update()
	sheet = v.sheet("Record the answer", kit.Column(24,
		formField("Answer", answer, "One line. A map lists it next to the ticket title."),
		formField("Reasoning", detail, "Optional. Markdown. Kept as a resolution entry linked from the ticket."),
		errorText, kit.Column(8, resolve, ruleOut, actionHint("Ruling out cancels the ticket, and the answer says why. A cancelled ticket cannot be reopened."))))
	sheet.OnClose = func() { alive = false }
	v.a.window.Canvas().Focus(answer)
}

func (v *ticketActions) edit() {
	v.issueForm(false)
}

func (v *ticketActions) issueForm(creating bool) {
	t := v.data.ticket
	caption, action, hint := "Edit ticket", "Save", "The slug stays "+t.Slug+"."
	if creating {
		t.Priority = domain.PriorityMedium
		caption, action, hint = "Create ticket", "Create", "The slug is derived from it."
	}
	title, body := kit.NewInput(""), multiline(t.Body)
	if creating {
		title.SetPlaceHolder("What needs doing?")
	}
	title.SetText(t.Title)
	priority := widget.NewSelect([]string{"low", "medium", "high"}, nil)
	priority.SetSelected(string(t.Priority))
	size := widget.NewSelect([]string{"Unsized", "1", "2", "3", "5", "8"}, nil)
	size.SetSelected("Unsized")
	if t.Size != 0 {
		size.SetSelected(strconv.Itoa(t.Size))
	}
	errText := kit.NewWrappedText("", kit.TextSmall)
	errText.Color = kit.ColorDestructive
	save := kit.NewButton(action, nil)
	var sheet *kit.Sheet
	alive, saving := true, false
	update := func() {
		if saving || strings.TrimSpace(title.Text) == "" {
			save.Disable()
		} else {
			save.Enable()
		}
	}
	title.OnChanged = func(string) { update() }
	save.OnTapped = func() {
		if saving || !alive || strings.TrimSpace(title.Text) == "" {
			return
		}
		points, _ := strconv.Atoi(size.Selected)
		edit := domain.IssueEdit{Title: title.Text, Body: body.Text, Priority: domain.Priority(priority.Selected), Size: points}
		saving = true
		update()
		async(v.a, func() (struct{}, error) {
			if creating {
				_, err := v.a.deps.Tickets.CreateTicket(context.Background(), v.data.scope.project.ID, edit)
				return struct{}{}, err
			}
			return struct{}{}, v.a.deps.Tickets.EditIssue(context.Background(), t.ID, edit)
		}, func(_ struct{}, err error) {
			saving = false
			if !v.a.current(v.visit) {
				return
			}
			if err != nil {
				if !v.a.handle(err) && alive {
					errText.Text = err.Error()
					errText.Refresh()
					update()
				}
				return
			}
			sheet.Hide()
			v.reload()
		})
	}
	update()
	sheet = v.sheet(caption, kit.Column(24,
		formField("Title", title, hint), formField("Description", body, "Markdown."),
		container.NewGridWithColumns(2, formField("Priority", priority, ""), formField("Size", size, "")), errText, save))
	sheet.OnClose = func() { alive = false }
	v.a.window.Canvas().Focus(title)
}

func (v *ticketActions) share() {
	label := kit.NewInput("Who is this link for?")
	errText := kit.NewWrappedText("", kit.TextSmall)
	errText.Color = kit.ColorDestructive
	links := kit.Column(8, actionHint("Loading links…"))
	create := kit.NewButton("Create link", nil)
	alive, busy := true, false
	update := func() {
		if busy || strings.TrimSpace(label.Text) == "" {
			create.Disable()
		} else {
			create.Enable()
		}
	}
	label.OnChanged = func(string) { update() }
	active := func() bool { return alive && v.a.current(v.visit) }
	showError := func(err error) {
		if !v.a.handle(err) && active() {
			errText.Text = err.Error()
			errText.Refresh()
		}
	}
	var load func()
	load = func() {
		async(v.a, func() ([]domain.ShareLink, error) {
			if v.sharePlan.ID != "" {
				return v.a.deps.Tickets.PlanShares(context.Background(), v.sharePlan.ProjectID, v.sharePlan.ID)
			}
			return v.a.deps.Tickets.Shares(context.Background(), v.data.ticket.ProjectID, v.data.ticket.ID)
		}, func(found []domain.ShareLink, err error) {
			if !active() {
				return
			}
			if err != nil {
				showError(err)
				return
			}
			links.Objects = nil
			if len(found) == 0 {
				links.Add(actionHint("No links yet."))
			}
			for _, link := range found {
				copy := kit.NewButton("Copy", nil)
				copy.Variant, copy.Sizing = kit.ButtonGhost, kit.ButtonSmall
				copy.OnTapped = func() {
					v.a.fyne.Clipboard().SetContent(v.a.deps.Tickets.ShareURL(link.Token))
					copy.Text = "Copied"
					copy.Refresh()
				}
				revoke := kit.NewButton("Revoke", nil)
				revoke.Variant, revoke.Sizing = kit.ButtonGhost, kit.ButtonSmall
				keep := kit.NewButton("Keep", nil)
				keep.Variant, keep.Sizing = kit.ButtonGhost, kit.ButtonSmall
				keep.Hide()
				confirming := false
				keep.OnTapped = func() {
					if busy {
						return
					}
					confirming = false
					keep.Hide()
					copy.Show()
					revoke.Text = "Revoke"
					revoke.Variant = kit.ButtonGhost
					revoke.Refresh()
				}
				revoke.OnTapped = func() {
					if busy {
						return
					}
					if !confirming {
						confirming = true
						copy.Hide()
						keep.Show()
						revoke.Text = "Confirm revoke"
						revoke.Variant = kit.ButtonDestructive
						revoke.Refresh()
						return
					}
					busy = true
					update()
					async(v.a, func() (struct{}, error) {
						return struct{}{}, v.a.deps.Tickets.RevokeShare(context.Background(), link.ID)
					}, func(_ struct{}, err error) {
						busy = false
						if !active() {
							return
						}
						update()
						if err != nil {
							showError(err)
							return
						}
						errText.Text = ""
						errText.Refresh()
						load()
					})
				}
				visit := "never opened"
				if !link.LastAccessedAt.IsZero() {
					visit = "opened " + link.LastAccessedAt.Local().Format(dateTimeLayout)
				}
				links.Add(kit.NewBox(kit.Column(8, kit.NewWrappedText(link.Label, kit.TextBody), actionHint("Created "+link.CreatedAt.Local().Format("Jan 2, 2006")+" · "+visit), kit.Row(8, copy, keep, revoke)), kit.Uniform(12)))
			}
			links.Refresh()
		})
	}
	create.OnTapped = func() {
		if busy || !active() || strings.TrimSpace(label.Text) == "" {
			return
		}
		busy = true
		update()
		text := label.Text
		async(v.a, func() (domain.ShareLink, error) {
			if v.sharePlan.ID != "" {
				return v.a.deps.Tickets.CreatePlanShare(context.Background(), v.sharePlan.ID, text)
			}
			return v.a.deps.Tickets.CreateShare(context.Background(), v.data.ticket.ID, text)
		}, func(link domain.ShareLink, err error) {
			busy = false
			if !active() {
				return
			}
			update()
			if err != nil {
				showError(err)
				return
			}
			v.a.fyne.Clipboard().SetContent(v.a.deps.Tickets.ShareURL(link.Token))
			label.SetText("")
			errText.Text = "Link created and copied."
			errText.Refresh()
			load()
		})
	}
	update()
	what := "ticket, with its tickets, plans, docs and journal,"
	if v.sharePlan.ID != "" {
		what = "plan and its tickets"
	}
	sheet := v.sheet("Share", kit.Column(24,
		actionHint("Anyone with a link can read this "+what+" without signing in, until you revoke it."),
		kit.Column(8, label, create), errText, kit.Column(8, sectionHeading("Links"), links)))
	sheet.OnClose = func() { alive = false }
	load()
	v.a.window.Canvas().Focus(label)
}
