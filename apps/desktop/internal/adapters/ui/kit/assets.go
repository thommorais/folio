package kit

import (
	_ "embed"

	"fyne.io/fyne/v2"
)

//go:embed assets/fonts/HedvigLettersSans-Regular.ttf
var sansFont []byte

//go:embed assets/fonts/HedvigLettersSerif.ttf
var serifFont []byte

var (
	FontSans  fyne.Resource = fyne.NewStaticResource("HedvigLettersSans-Regular.ttf", sansFont)
	FontSerif fyne.Resource = fyne.NewStaticResource("HedvigLettersSerif.ttf", serifFont)
)
