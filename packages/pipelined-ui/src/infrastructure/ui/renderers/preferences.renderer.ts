import { html, type TemplateResult } from 'lit'
import { tv } from 'tailwind-variants'
import type { Preferences, WidgetPosition } from '../../../domain/value-objects/preferences.vo'
import { WIDGET_POSITIONS } from '../../../domain/value-objects/preferences.vo'

type PreferencesRenderer = {
	renderPreferences: (preferences: Preferences) => TemplateResult
}

const positionOption = tv({
	base: 'position-option',
	variants: {
		active: {
			true: 'position-option-active',
		},
	},
})

const LABELS: Record<WidgetPosition, string> = {
	'top-left': 'Top left',
	'top-right': 'Top right',
	'bottom-left': 'Bottom left',
	'bottom-right': 'Bottom right',
	'center-left': 'Center left',
	'center-right': 'Center right',
}

// Each corner preview places a marker in the matching corner of a mini page.
const CORNER_CLASS: Record<WidgetPosition, string> = {
	'top-left': 'top-1 left-1',
	'top-right': 'top-1 right-1',
	'bottom-left': 'bottom-1 left-1',
	'bottom-right': 'bottom-1 right-1',
	'center-left': 'left-1 top-1/2 -translate-y-1/2',
	'center-right': 'right-1 top-1/2 -translate-y-1/2',
}

const createPreferencesRenderer = (): PreferencesRenderer => ({
	renderPreferences: (preferences: Preferences): TemplateResult => html`
		<div class="preferences">
			<div class="preference-row">
				<div class="preference-copy">
					<p class="preference-title">Position</p>
					<p class="preference-hint">Which corner the toolbar sits in.</p>
				</div>
			</div>
			<div class="position-grid" role="radiogroup" aria-label="Toolbar position">
				${WIDGET_POSITIONS.map(
					position => html`
						<button
							class="${positionOption({ active: preferences.position === position })}"
							data-position="${position}"
							role="radio"
							aria-checked="${preferences.position === position}"
						>
							<span class="position-preview">
								<span class="position-marker ${CORNER_CLASS[position]}"></span>
							</span>
							<span class="position-label">${LABELS[position]}</span>
						</button>
					`,
				)}
			</div>

		</div>
	`,
})

export { createPreferencesRenderer }
export type { PreferencesRenderer }
