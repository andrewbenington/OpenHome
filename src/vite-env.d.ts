/// <reference types="vite/client" />

import 'vitest'

declare module 'vitest' {
  export interface ProvidedContext {
    projectRoot: string
  }
}
