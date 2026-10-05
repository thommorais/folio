import type { Issue } from './issue'

export const isTopLevel = (issue: Issue): boolean => issue.parentId === undefined
