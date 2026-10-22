package domain

type Topic string

const (
	TopicAll       Topic = "all"
	TopicClients   Topic = "clients"
	TopicDomains   Topic = "domains"
	TopicProjects  Topic = "projects"
	TopicIssues    Topic = "issues"
	TopicPlans     Topic = "plans"
	TopicEntries   Topic = "entries"
	TopicKnowledge Topic = "knowledge"
)

var Topics = []Topic{TopicClients, TopicDomains, TopicProjects, TopicIssues, TopicPlans, TopicEntries, TopicKnowledge}

type Change struct {
	Topic     Topic
	ID        string
	ProjectID string
}
