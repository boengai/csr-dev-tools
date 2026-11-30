import { test } from '@playwright/test'

test.describe('Alpha', () => {
  // The same, for the line that picks Alpha in shared.journey.ts.
  test('reads like shared.journey.ts does', () => {})
  test('converts', () => {})
  test('fits a mobile viewport', () => {})
})
test.describe('Beta', () => {
  test('converts', () => {})
  test('fits a mobile viewport', () => {})
})
