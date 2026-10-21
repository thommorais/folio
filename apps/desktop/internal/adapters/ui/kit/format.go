package kit

import (
	"fmt"
	"strings"
	"time"
	"unicode"
	"unicode/utf8"
)

func RelativeTime(at, now time.Time) string {
	if at.IsZero() {
		return ""
	}

	elapsed := now.Sub(at)
	day := 24 * time.Hour
	switch {
	case elapsed < time.Minute:
		return "just now"
	case elapsed < time.Hour:
		return ago(int(elapsed/time.Minute), "minute")
	case elapsed < day:
		return ago(int(elapsed/time.Hour), "hour")
	case elapsed < 7*day:
		return ago(int(elapsed/day), "day")
	case elapsed < 30*day:
		return ago(int(elapsed/(7*day)), "week")
	case elapsed < 365*day:
		return ago(int(elapsed/(30*day)), "month")
	}
	return ago(int(elapsed/(365*day)), "year")
}

func ago(n int, unit string) string {
	if n == 1 {
		return fmt.Sprintf("1 %s ago", unit)
	}
	return fmt.Sprintf("%d %ss ago", n, unit)
}

func Initials(name, email string) string {
	words := strings.Fields(name)
	if len(words) == 0 {
		email = strings.TrimSpace(email)
		if email == "" {
			return ""
		}
		words = []string{email}
	}

	out := firstLetter(words[0])
	if len(words) > 1 {
		out += firstLetter(words[len(words)-1])
	}
	return out
}

func firstLetter(word string) string {
	r, _ := utf8.DecodeRuneInString(word)
	return string(unicode.ToUpper(r))
}
