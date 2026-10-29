import { html, nothing, type TemplateResult } from 'lit'
import type { AuthSession } from '../../../domain/value-objects/auth-session.vo'

export type LoginRenderer = {
	renderLogin: (session: AuthSession) => TemplateResult
}

export const LOGIN_FORM_ID = 'login-form'
export const LOGIN_TOGGLE_ID = 'login-toggle-btn'
export const LOGIN_EMAIL_ID = 'login-email'
export const LOGIN_PASSWORD_ID = 'login-password'

export const createLoginRenderer = (): LoginRenderer => ({
	renderLogin: session => {
		const pending = session.status === 'pending'

		return html`
			<div class="panel login-panel">
				<form class="login" id="${LOGIN_FORM_ID}" novalidate>
					<div class="login-intro">
						<h2 class="login-heading">Sign in</h2>
					</div>

					<div class="login-field">
						<label class="login-label" for="${LOGIN_EMAIL_ID}">Email</label>
						<input
							class="login-input"
							id="${LOGIN_EMAIL_ID}"
							name="email"
							type="email"
							autocomplete="username"
							spellcheck="false"
							?disabled=${pending}
						/>
					</div>

					<div class="login-field">
						<label class="login-label" for="${LOGIN_PASSWORD_ID}">Password</label>
						<input
							class="login-input"
							id="${LOGIN_PASSWORD_ID}"
							name="password"
							type="password"
							autocomplete="current-password"
							?disabled=${pending}
						/>
					</div>

					${session.error ? html`<p class="login-error" role="alert">${session.error}</p>` : nothing}

					<button class="btn-solid btn-dark login-submit" type="submit" ?disabled=${pending}>
						${pending ? 'Signing in…' : 'Login'}
					</button>
				</form>
			</div>
		`
	},
})
