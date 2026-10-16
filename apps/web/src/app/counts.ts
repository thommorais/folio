const entities = ['tickets', 'plans', 'journal', 'logs'] as const

type Entity = (typeof entities)[number]

export { entities }
export type { Entity }
