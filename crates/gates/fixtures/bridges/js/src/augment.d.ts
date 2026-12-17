// A declaration file is erased: its side-effect import of a dev-only package, for module augmentation, loads nothing.
import 'dev-only'

declare module 'declared' {
  export const augmented: string
}
