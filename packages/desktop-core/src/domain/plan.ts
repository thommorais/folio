const PLAN_STATUSES = ['draft', 'active', 'done', 'abandoned'] as const

type PlanStatus = (typeof PLAN_STATUSES)[number]

type Plan = {
	readonly id: string
	readonly projectId: string
	readonly ticketId?: string
	readonly slug: string
	readonly title: string
	readonly goal: string
	readonly status: PlanStatus
	readonly tags: readonly string[]
	readonly createdBy: string
	readonly createdAt: Date
	readonly updatedAt: Date
}

const isOpenPlan = (plan: Plan): boolean => plan.status === 'draft' || plan.status === 'active'

const planStatusRank = (status: PlanStatus): number => PLAN_STATUSES.indexOf(status)

export { isOpenPlan, PLAN_STATUSES, planStatusRank }
export type { Plan, PlanStatus }
