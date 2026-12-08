import { type Dictionary, insert, t } from 'intlayer'

const plansContent = {
	key: 'plans',
	content: {
		title: t({ en: 'Plans' }),
		underProject: t({ en: 'Under the project' }),
		underTicket: t({ en: insert('Under {{ticket}}') }),
		empty: t({ en: 'No plans yet.' }),
		emptyHint: t({ en: 'Create one from the CLI: folio plan create "<title>" --project <project>' }),
		goal: t({ en: 'Goal' }),
		noGoal: t({ en: 'No goal written.' }),
		steps: t({ en: 'Steps' }),
		noSteps: t({ en: 'No steps yet. A step is a ticket attached to this plan.' }),
		addStep: t({ en: 'Add a step' }),
		activity: t({ en: 'Activity on this plan' }),
		noActivity: t({ en: 'No activity on this plan yet.' }),
		updated: t({ en: insert('updated {{age}}') }),
		underProjectMeta: t({ en: 'under the project' }),
		underTicketMeta: t({ en: insert('under {{ticket}}') }),
		goneTitle: t({ en: 'This plan no longer exists' }),
		goneDetail: t({ en: 'It may have been deleted. Its steps stay in the project as tickets.' }),
		backToPlans: t({ en: 'Plans' }),
		loadFailed: t({ en: 'Could not load the plans.' }),
		statuses: {
			draft: t({ en: 'draft' }),
			active: t({ en: 'active' }),
			done: t({ en: 'done' }),
			abandoned: t({ en: 'abandoned' }),
		},
		share: t({ en: 'Share' }),
		newPlan: t({ en: 'New plan' }),
		draftTitle: t({ en: 'Plan title' }),
		draftGoal: t({ en: 'Goal' }),
		draftStatus: t({ en: 'Status' }),
		attachTo: t({ en: 'Under' }),
		create: t({ en: 'Create plan' }),
		creating: t({ en: 'Creating…' }),
		cancel: t({ en: 'Cancel' }),
		createErrors: {
			invalid: t({ en: 'The title needs a letter or a digit.' }),
			'not-found': t({ en: 'This project no longer exists.' }),
			unavailable: t({ en: 'The plan was not created. Try again.' }),
		},
	},
} satisfies Dictionary

export default plansContent
