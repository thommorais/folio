import { displayName, type WidgetUser } from './user.vo'

type AuthorId = string

/** Maps author ids to display names, filled from the team directory. */
type Directory = ReadonlyMap<AuthorId, string>

const UNKNOWN_AUTHOR = 'Unknown'

type AuthorSources = {
	/** Set by the host page, which may know the user better than we do. */
	readonly user: WidgetUser | null | undefined
	/** The user behind the widget's own signed-in session. */
	readonly session: WidgetUser | null | undefined
}

/**
 * The id stamped on new records. Deliberately the session's id and not the
 * host-provided one: a host app's user id belongs to that app and would not
 * resolve against the backend's users. The *name* still prefers the host (see
 * `authorName`), which is why the two differ.
 */
const resolveAuthorId = ({ session }: AuthorSources): AuthorId | null => session?.id ?? null

/**
 * Renders an author id for display. The signed-in user resolves from their own
 * session so their messages are named before the directory loads; everyone else
 * comes from the directory. A deleted author has a null id and reads "Unknown".
 */
const authorName = (id: AuthorId | null, directory: Directory, self?: WidgetUser | null): string => {
	if (id === null) return UNKNOWN_AUTHOR
	if (self && self.id === id) return displayName(self, UNKNOWN_AUTHOR)

	return directory.get(id) || UNKNOWN_AUTHOR
}

/**
 * Whether an author id is the signed-in user, used to gate destructive actions.
 * A null id never matches: otherwise anyone could act on an orphaned record
 * whose author was deleted.
 */
const isSelf = (id: AuthorId | null, self: WidgetUser | null | undefined): boolean =>
	id !== null && self !== null && self !== undefined && self.id === id

/**
 * Resolves an author id to a display name. Passed to renderers so they never
 * see a raw id: `initialsOf` splits on whitespace, so an id would render as a
 * single meaningless initial.
 */
type AuthorNamer = (id: AuthorId | null) => string

const createAuthorNamer =
	(directory: Directory, self?: WidgetUser | null): AuthorNamer =>
	id =>
		authorName(id, directory, self)

export { authorName, createAuthorNamer, isSelf, resolveAuthorId, UNKNOWN_AUTHOR }
export type { AuthorId, AuthorNamer, AuthorSources, Directory }
