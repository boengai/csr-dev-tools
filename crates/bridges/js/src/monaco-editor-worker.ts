// The entry of Monaco's editor worker (bridge-monaco.editor.worker.js): the one
// file Monaco's own `editor.worker` is, bundled whole, since the bridge's outputs
// import nothing. Monaco's module sets `self.onmessage` when it runs.
import 'monaco-editor/esm/vs/editor/editor.worker.js'
