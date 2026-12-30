import { render } from '@solidjs/web'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { App } from './app'
import { applyTheme, storedTheme } from './app/theme'
import { followThemeBackground } from './app/window-background'
import './styles.css'

applyTheme(storedTheme())

render(() => <App />, document.getElementById('root')!)

if (isTauri()) {
	setTimeout(() => {
		followThemeBackground()
		void getCurrentWindow().show()
	})
}
