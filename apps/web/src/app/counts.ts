const entities = ['tickets', 'plans', 'journal'] as const

type Entity = (typeof entities)[number]

export { entities }
export type { Entity }
