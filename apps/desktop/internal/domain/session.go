package domain

type Session struct {
	URL   string
	Token string
	Email string
	Name  string
}

func (s Session) Valid() bool {
	return s.URL != "" && s.Token != ""
}
