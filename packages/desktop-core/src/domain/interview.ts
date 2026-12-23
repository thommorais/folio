const INTERVIEW_STATUSES = ['active', 'completed', 'abandoned'] as const
const QUESTION_STATUSES = ['open', 'answered', 'skipped'] as const

type InterviewStatus = (typeof INTERVIEW_STATUSES)[number]
type QuestionStatus = (typeof QUESTION_STATUSES)[number]

type InterviewOption = {
	readonly key: string
	readonly text: string
}

type InterviewRecommendation = {
	readonly option: string
	readonly why: string
}

type InterviewAnswer = {
	readonly kind: string
	readonly option?: string
	readonly text?: string
}

type InterviewMessage = {
	readonly role: string
	readonly body: string
	readonly at: Date
}

type InterviewQuestion = {
	readonly id: string
	readonly round: number
	readonly deps: readonly string[]
	readonly title: string
	readonly body: string
	readonly options: readonly InterviewOption[]
	readonly recommendation?: InterviewRecommendation
	readonly status: QuestionStatus
	readonly durable: boolean
	readonly answer?: InterviewAnswer
	readonly thread: readonly InterviewMessage[]
}

type InterviewTerm = {
	readonly term: string
	readonly definition: string
	readonly avoid: readonly string[]
}

type Interview = {
	readonly id: string
	readonly projectId: string
	readonly slug: string
	readonly topic: string
	readonly status: InterviewStatus
	readonly ticketId?: string
	readonly terms: readonly InterviewTerm[]
	readonly questions: readonly InterviewQuestion[]
	readonly createdBy: string
	readonly finishedAt?: Date
	readonly createdAt: Date
	readonly updatedAt: Date
}

type InterviewRound = {
	readonly round: number
	readonly questions: readonly InterviewQuestion[]
}

const openQuestions = (interview: Interview): readonly InterviewQuestion[] =>
	interview.questions.filter(question => question.status === 'open')

const durableAnswers = (interview: Interview): number =>
	interview.questions.filter(question => question.durable && question.status === 'answered').length

const settledCount = (interview: Interview): number =>
	interview.questions.filter(question => question.status !== 'open').length

const interviewRounds = (interview: Interview): readonly InterviewRound[] => {
	const rounds = new Map<number, InterviewQuestion[]>()
	for (const question of interview.questions) {
		rounds.set(question.round, [...(rounds.get(question.round) ?? []), question])
	}
	return [...rounds.entries()]
		.sort(([left], [right]) => left - right)
		.map(([round, questions]) => ({ round, questions }))
}

const nextQuestion = (interview: Interview): InterviewQuestion | undefined =>
	openQuestions(interview)[0] ?? interview.questions[0]

export {
	durableAnswers,
	INTERVIEW_STATUSES,
	interviewRounds,
	nextQuestion,
	openQuestions,
	QUESTION_STATUSES,
	settledCount,
}
export type {
	Interview,
	InterviewAnswer,
	InterviewMessage,
	InterviewOption,
	InterviewQuestion,
	InterviewRecommendation,
	InterviewRound,
	InterviewStatus,
	InterviewTerm,
	QuestionStatus,
}
