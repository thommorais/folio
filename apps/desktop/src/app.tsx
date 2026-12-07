import { IntlayerProvider } from 'solid-intlayer'
import { ContainerProvider } from './app/container'
import { createDesktopRouter } from './router'

const Router = createDesktopRouter()

export function App() {
	return (
		<IntlayerProvider>
			<ContainerProvider>
				<Router>{props => props.children}</Router>
			</ContainerProvider>
		</IntlayerProvider>
	)
}
