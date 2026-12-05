// A module worker that breaks the post-migration CSP, for the CSP fixture's
// must-fail check (e2e/parity/csp.spec.ts): `eval` is not in script-src, so the
// policy blocks it and raises a `securitypolicyviolation` here, on the worker.
// The worker catches its own error, so nothing the test sees fails but that
// report, and posts back that it is done once the report's task has run.
try {
  ;(0, eval)('1')
} catch {
  // Blocked, as it should be.
}
setTimeout(() => postMessage('done'), 100)
