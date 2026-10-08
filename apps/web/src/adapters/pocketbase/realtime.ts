import type { LiveSource } from '@thom/pb/realtime'
import type { ANY } from '_/types'

type Realtime = Pick<LiveSource<ANY, ANY>, 'client' | 'connection'>

export type { Realtime }
