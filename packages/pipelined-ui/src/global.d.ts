declare namespace JSX {
	interface IntrinsicElements {
		'pipelined-widget': {
			'storage-key'?: string
		}
	}
}

declare global {
	namespace React {
		namespace JSX {
			interface IntrinsicElements {
				'pipelined-widget': {
					'storage-key'?: string
				}
			}
		}
	}
}

export {}
