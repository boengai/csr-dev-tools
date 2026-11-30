import { test } from '@playwright/test'

test.describe('Alpha', () => {
  test('converts', () => {})
  test('fits a mobile viewport', () => {})
})
test.describe('Beta', () => {
  // Names the file of the line that picks Beta, which must not make this that line's test.
  test('reads like other.journey.ts does', () => {})
  test('converts', () => {})
  test('fits a mobile viewport', () => {})
})
test.describe('Gamma', () => {
  test('converts', () => {})
  test('fits a mobile viewport', () => {})
})
