export const entities = ['tickets', 'plans', 'todos', 'journal'] as const

export type Entity = (typeof entities)[number]
