package kit

import (
	"image/color"

	"fyne.io/fyne/v2"
	"fyne.io/fyne/v2/canvas"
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
	Text     string
	Icon     IconName
	Variant  ButtonVariant
	Sizing   ButtonSize
	OnTapped func()

	hovered bool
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
	if b.Disabled() || b.OnTapped == nil {
		return
	}
	b.OnTapped()
}

func (b *Button) MouseIn(*desktop.MouseEvent) {
	b.hovered = true
	b.Refresh()
}

func (b *Button) MouseMoved(*desktop.MouseEvent) {}

func (b *Button) MouseOut() {
	b.hovered = false
	b.Refresh()
}

func (b *Button) Cursor() desktop.Cursor {
	if b.Disabled() {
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

	if b.Disabled() {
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
		button: b,
		bg:     canvas.NewRectangle(color.Transparent),
		label:  canvas.NewText(b.Text, nil),
		icon:   canvas.NewImageFromResource(nil),
	}
	r.icon.FillMode = canvas.ImageFillContain
	r.Refresh()
	return r
}

type buttonRenderer struct {
	button *Button
	bg     *canvas.Rectangle
	label  *canvas.Text
	icon   *canvas.Image
}

func (r *buttonRenderer) MinSize() fyne.Size {
	height, padX, _, iconSize := r.button.metrics()
	if r.button.Sizing == ButtonIconOnly {
		return fyne.NewSquareSize(height)
	}
	width := padX * 2
	if r.button.Icon != "" {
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

	content := float32(0)
	if r.button.Icon != "" {
		content += iconSize
	}
	textSize := r.label.MinSize()
	if r.button.Text != "" {
		if r.button.Icon != "" {
			content += SpaceSmall
		}
		content += textSize.Width
	}

	x := (size.Width - content) / 2
	if r.button.Icon != "" {
		r.icon.Resize(fyne.NewSquareSize(iconSize))
		r.icon.Move(fyne.NewPos(x, (size.Height-iconSize)/2))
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
	r.label.TextSize = textSize
	r.label.Color = fg
	r.label.Hidden = r.button.Text == ""
	r.label.Refresh()

	r.icon.Hidden = r.button.Icon == ""
	if r.button.Icon != "" {
		r.icon.Resource = IconResource(r.button.Icon, fg)
		r.icon.Refresh()
	}
	r.Layout(r.button.Size())
}

func (r *buttonRenderer) Objects() []fyne.CanvasObject {
	return []fyne.CanvasObject{r.bg, r.icon, r.label}
}

func (r *buttonRenderer) Destroy() {}
