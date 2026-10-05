export const entities = ['tickets', 'plans', 'journal'] as const

export type Entity = (typeof entities)[number]
