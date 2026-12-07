import { type Dictionary, t } from 'intlayer'

const statesContent = {
	key: 'states',
	content: {
		loading: t({ en: 'Loading' }),
		retry: t({ en: 'Retry' }),
	},
} satisfies Dictionary

export default statesContent
