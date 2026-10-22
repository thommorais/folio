package ui

import (
	"errors"
	"strings"

	"folio/desktop/internal/adapters/ui/kit"
	"fyne.io/fyne/v2"
)

type requiredInput struct {
	input     *kit.Input
	feedback  *kit.WrappedText
	content   *fyne.Container
	message   string
	attempted bool
}

func newRequiredInput(input *kit.Input, message string) *requiredInput {
	feedback := kit.NewWrappedText(message, kit.TextSmall)
	feedback.Color = kit.ColorDestructive
	feedback.Hide()
	field := &requiredInput{input: input, message: message, feedback: feedback, content: kit.Column(4, input, feedback)}
	input.AlwaysShowValidationError = true
	input.Validator = func(string) error {
		if field.attempted && field.empty() {
			return errors.New(message)
		}
		return nil
	}
	return field
}

func (f *requiredInput) empty() bool {
	if f.input.Password {
		return f.input.Text == ""
	}
	return strings.TrimSpace(f.input.Text) == ""
}

func (f *requiredInput) refresh() {
	if !f.attempted {
		return
	}
	wasVisible := f.feedback.Visible()
	if f.empty() {
		f.input.SetValidationError(errors.New(f.message))
		f.feedback.Show()
	} else {
		f.input.SetValidationError(nil)
		f.feedback.Hide()
	}
	if wasVisible != f.feedback.Visible() {
		f.refreshLayout()
	}
}

func (f *requiredInput) refreshLayout() {
	f.content.Refresh()
	if c := fyne.CurrentApp().Driver().CanvasForObject(f.input); c != nil {
		if overlay := c.Overlays().Top(); overlay != nil {
			overlay.Refresh()
		} else if c.Content() != nil {
			c.Content().Refresh()
		}
	}
}

func (f *requiredInput) validate(c fyne.Canvas) bool {
	f.attempted = true
	f.refresh()
	if f.empty() {
		c.Focus(f.input)
		return false
	}
	return true
}

func (f *requiredInput) reset() {
	f.attempted = false
	f.input.SetValidationError(nil)
	f.feedback.Hide()
	f.refreshLayout()
}
