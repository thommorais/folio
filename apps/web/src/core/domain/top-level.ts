import type { Issue } from './issue'

const isTopLevel = (issue: Issue): boolean => issue.parentId === undefined

export { isTopLevel }
