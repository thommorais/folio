package kit

import (
	"image/color"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
	"fyne.io/fyne/v2/container"
	"fyne.io/fyne/v2/driver/desktop"
	"fyne.io/fyne/v2/theme"
	"fyne.io/fyne/v2/widget"
)

type ButtonVariant int

const (
	ButtonSolid ButtonVariant = iota
	ButtonOutline
	ButtonSecondary
	ButtonGhost
	ButtonDestructive
	ButtonLink
	ButtonOutlineMuted
)

type ButtonSize int

const (
	ButtonMedium ButtonSize = iota
	ButtonSmall
	ButtonLarge
	ButtonIconOnly
	ButtonXSmall
)

type Button struct {
	widget.DisableableWidget
	Text        string
	Icon        IconName
	Variant     ButtonVariant
	Sizing      ButtonSize
	OnTapped    func()
	Loading     bool
	LoadingText string
	Content     fyne.CanvasObject
	OnKey       func(*fyne.KeyEvent) bool

	hovered bool
	focused bool
	pressed bool
}

func NewButton(text string, onTapped func()) *Button {
	b := &Button{Text: text, OnTapped: onTapped}
	b.ExtendBaseWidget(b)
	return b
}

func NewIconButton(icon IconName, onTapped func()) *Button {
	b := &Button{Icon: icon, Variant: ButtonOutline, Sizing: ButtonIconOnly, OnTapped: onTapped}
	b.ExtendBaseWidget(b)
	return b
}

func (b *Button) Tapped(*fyne.PointEvent) {
	if b.Disabled() || b.Loading || b.OnTapped == nil {
		return
	}
	if c := fyne.CurrentApp().Driver().CanvasForObject(b); c != nil {
		c.Focus(b)
	}
	b.OnTapped()
}

func (b *Button) SetLoading(loading bool) { b.Loading = loading; b.Refresh() }
func (b *Button) FocusGained()            { b.focused = true; b.Refresh() }
func (b *Button) FocusLost()              { b.focused = false; b.Refresh() }
func (b *Button) TypedRune(rune)          {}
func (b *Button) TypedKey(key *fyne.KeyEvent) {
	if b.OnKey != nil && b.OnKey(key) {
		return
	}
	if key.Name == fyne.KeyReturn || key.Name == fyne.KeyEnter || key.Name == fyne.KeySpace {
		b.Tapped(nil)
	}
}

func (b *Button) MouseIn(*desktop.MouseEvent) {
	b.hovered = true
	b.Refresh()
}

func (b *Button) MouseMoved(*desktop.MouseEvent) {}

func (b *Button) MouseOut() {
	b.hovered = false
	b.pressed = false
	b.Refresh()
}

func (b *Button) MouseDown(event *desktop.MouseEvent) {
	if event.Button == desktop.MouseButtonPrimary && !b.Disabled() && !b.Loading {
		b.pressed = true
		b.Refresh()
	}
}

func (b *Button) MouseUp(*desktop.MouseEvent) {
	b.pressed = false
	b.Refresh()
}

func (b *Button) Cursor() desktop.Cursor {
	if b.Disabled() || b.Loading {
		return desktop.DefaultCursor
	}
	return desktop.PointerCursor
}

func (b *Button) colors() (bg, border, fg color.Color) {
	hover := b.hovered && !b.Disabled()
	transparent := color.Color(color.Transparent)

	switch b.Variant {
	case ButtonOutline:
		bg, border, fg = transparent, Color(ColorBorder), Color(theme.ColorNameForeground)
		if hover {
			bg, fg = Color(ColorAccent), Color(ColorAccentForeground)
		}
	case ButtonSecondary:
		bg, border, fg = Color(ColorSecondary), transparent, Color(ColorSecondaryForeground)
		if hover {
			bg = WithAlpha(bg, 0.8)
		}
	case ButtonGhost:
		bg, border, fg = transparent, transparent, Color(theme.ColorNameForeground)
		if hover {
			bg, fg = Color(ColorAccent), Color(ColorAccentForeground)
		}
	case ButtonDestructive:
		bg, border, fg = Color(ColorDestructive), transparent, Color(ColorDestructiveForeground)
		if hover {
			bg = WithAlpha(bg, 0.9)
		}
	case ButtonOutlineMuted:
		bg, border, fg = transparent, Color(ColorBorder), Color(ColorDim)
		if hover {
			fg = Color(theme.ColorNameForeground)
		}
	case ButtonLink:
		bg, border, fg = transparent, transparent, Color(ColorPrimary)
		if hover {
			fg = Color(ColorDim)
		}
	default:
		bg, border, fg = Color(ColorPrimary), transparent, Color(ColorPrimaryForeground)
		if hover {
			bg = WithAlpha(bg, 0.9)
		}
	}

	if b.pressed && !b.Disabled() && !b.Loading {
		switch b.Variant {
		case ButtonGhost, ButtonOutline, ButtonOutlineMuted, ButtonLink:
			bg = Color(ColorAccent)
		default:
			bg = WithAlpha(bg, 0.8)
		}
	}
	if b.focused && !b.Disabled() {
		border = Color(theme.ColorNamePrimary)
	}
	if b.Disabled() || b.Loading {
		bg, border, fg = WithAlpha(bg, 0.5), WithAlpha(border, 0.5), WithAlpha(fg, 0.5)
	}
	return bg, border, fg
}

func (b *Button) metrics() (height, padX, textSize, iconSize float32) {
	switch b.Sizing {
	case ButtonSmall:
		return 32, 12, SizeTextSmall, 14
	case ButtonLarge:
		return 40, 32, SizeText, SizeIcon
	case ButtonIconOnly:
		return SizeControl, 0, SizeText, SizeIcon
	case ButtonXSmall:
		return 28, 8, SizeTextSmall, 12
	}
	return SizeControl, 16, SizeText, SizeIcon
}

func (b *Button) CreateRenderer() fyne.WidgetRenderer {
	r := &buttonRenderer{
		button:   b,
		bg:       canvas.NewRectangle(color.Transparent),
		label:    canvas.NewText(b.Text, nil),
		icon:     canvas.NewImageFromResource(nil),
		activity: widget.NewActivity(),
	}
	r.icon.FillMode = canvas.ImageFillContain
	r.indicator = container.NewThemeOverride(r.activity, buttonActivityTheme{button: b})
	r.Refresh()
	return r
}

type buttonRenderer struct {
	button    *Button
	bg        *canvas.Rectangle
	label     *canvas.Text
	icon      *canvas.Image
	activity  *widget.Activity
	indicator *container.ThemeOverride
}

func (r *buttonRenderer) MinSize() fyne.Size {
	height, padX, _, iconSize := r.button.metrics()
	if r.button.Content != nil && !r.button.Loading {
		contentSize := r.button.Content.MinSize()
		return fyne.NewSize(contentSize.Width+padX*2, max(contentSize.Height, height))
	}
	if r.button.Sizing == ButtonIconOnly {
		return fyne.NewSquareSize(height)
	}
	width := padX * 2
	if r.button.Icon != "" || r.button.Loading {
		width += iconSize
		if r.button.Text != "" {
			width += SpaceSmall
		}
	}
	if r.button.Text != "" {
		width += r.label.MinSize().Width
	}
	return fyne.NewSize(width, height)
}

func (r *buttonRenderer) Layout(size fyne.Size) {
	r.bg.Resize(size)
	_, _, _, iconSize := r.button.metrics()
	if r.button.Content != nil && !r.button.Loading {
		contentSize := r.button.Content.MinSize()
		r.button.Content.Move(fyne.NewPos((size.Width-contentSize.Width)/2, (size.Height-contentSize.Height)/2))
		r.button.Content.Resize(contentSize)
	}

	content := float32(0)
	if r.button.Icon != "" || r.button.Loading {
		content += iconSize
	}
	textSize := r.label.MinSize()
	if (r.button.Text != "" || r.button.Loading) && r.button.Sizing != ButtonIconOnly {
		if r.button.Icon != "" || r.button.Loading {
			content += SpaceSmall
		}
		content += textSize.Width
	}

	x := (size.Width - content) / 2
	if r.button.Icon != "" || r.button.Loading {
		r.icon.Resize(fyne.NewSquareSize(iconSize))
		r.icon.Move(fyne.NewPos(x, (size.Height-iconSize)/2))
		r.activity.Resize(fyne.NewSquareSize(iconSize))
		r.indicator.Resize(fyne.NewSquareSize(iconSize))
		r.indicator.Move(fyne.NewPos(x, (size.Height-iconSize)/2))
		x += iconSize + SpaceSmall
	}
	r.label.Resize(textSize)
	r.label.Move(fyne.NewPos(x, (size.Height-textSize.Height)/2))
}

func (r *buttonRenderer) Refresh() {
	bg, border, fg := r.button.colors()
	_, _, textSize, _ := r.button.metrics()

	r.bg.FillColor = bg
	r.bg.StrokeColor = border
	r.bg.StrokeWidth = BorderWidth
	r.bg.Refresh()

	r.label.Text = r.button.Text
	if r.button.Loading {
		r.label.Text = r.button.LoadingText
		if r.label.Text == "" {
			r.label.Text = "Working…"
		}
	}
	r.label.TextSize = textSize
	r.label.Color = fg
	r.label.Hidden = (r.button.Text == "" && !r.button.Loading) || r.button.Sizing == ButtonIconOnly
	if r.button.Content != nil {
		r.button.Content.Hide()
		if !r.button.Loading {
			r.label.Hidden = true
			r.button.Content.Show()
			r.button.Content.Refresh()
		}
	}
	r.label.Refresh()

	r.icon.Hidden = r.button.Icon == "" || r.button.Loading
	if r.button.Loading {
		r.indicator.Show()
		r.activity.Show()
		r.activity.Start()
	} else {
		r.activity.Stop()
		r.activity.Hide()
		r.indicator.Hide()
	}
	if r.button.Icon != "" && !r.button.Loading {
		r.icon.Resource = IconResource(r.button.Icon, fg)
		r.icon.Refresh()
	}
	r.Layout(r.button.Size())
}

func (r *buttonRenderer) Objects() []fyne.CanvasObject {
	objects := []fyne.CanvasObject{r.bg, r.icon, r.indicator, r.label}
	if r.button.Content != nil {
		objects = append(objects, r.button.Content)
	}
	return objects
}

func (r *buttonRenderer) Destroy() { r.activity.Stop() }

type buttonActivityTheme struct {
	borderlessTheme
	button *Button
}

func (t buttonActivityTheme) Color(name fyne.ThemeColorName, variant fyne.ThemeVariant) color.Color {
	if name == theme.ColorNameForeground {
		_, _, foreground := t.button.colors()
		return foreground
	}
	return t.current().Color(name, variant)
}
