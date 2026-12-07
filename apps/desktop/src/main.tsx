import { render } from '@solidjs/web'
import { App } from './app'
import { applyTheme, storedTheme } from './app/theme'
import './styles.css'

applyTheme(storedTheme())

render(() => <App />, document.getElementById('root')!)
