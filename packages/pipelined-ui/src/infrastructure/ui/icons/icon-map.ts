import { iconChat, iconCheck, iconDoc, iconGear, iconInbox, iconLibrary } from './widget.icons'

const icons: Record<string, string> = {
	chat: iconChat,
	doc: iconDoc,
	inbox: iconInbox,
	library: iconLibrary,
	check: iconCheck,
	gear: iconGear,
}

export const iconFor = (name: string): string => icons[name] ?? iconChat
