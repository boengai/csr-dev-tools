// The probe bridge: the smallest module the bridge build, the output check and
// the `bridge:probe` byte row can run on. No Tool calls it.
export const probe = (): string => 'probe'
