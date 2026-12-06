import { expect, type Page, test } from '@playwright/test'

import { card, codeInput, copyButton, toast, toolSurface } from './helpers/selectors'

const output = (page: Page) => toolSurface(page).locator('[data-slot="tool-output"]')
const status = (page: Page) => toolSurface(page).locator('[data-slot="tool-status"]')

// Self-signed RSA 2048 cert with SAN, Key Usage, EKU, Basic Constraints
// CN=test.example.com, O=Test Org, C=US — valid 2026-02-24 to 2027-02-24
const VALID_CERT_PEM = `-----BEGIN CERTIFICATE-----
MIIDvjCCAqagAwIBAgIUDEuElwk2Ce7TKKXReJ3wEnCVHqUwDQYJKoZIhvcNAQEL
BQAwOzEZMBcGA1UEAwwQdGVzdC5leGFtcGxlLmNvbTERMA8GA1UECgwIVGVzdCBP
cmcxCzAJBgNVBAYTAlVTMB4XDTI2MDIyNDA5NDUyMFoXDTI3MDIyNDA5NDUyMFow
OzEZMBcGA1UEAwwQdGVzdC5leGFtcGxlLmNvbTERMA8GA1UECgwIVGVzdCBPcmcx
CzAJBgNVBAYTAlVTMIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAp6kC
ZS+8HC+laVdGsUfi2xO96tmqYz5wREBXR2Oab3sV6SK9NpciKQpZiPGQelNhL9OQ
f4xAaAYcrcuSiRsnk/wV30L+YKFAhhioIcTdQZfHpzxnf1IUePBbNWzwuFfCMiHV
BHJO9YY6tCakqlmRqoir98UZJIB3kWRIA6UXXvAHfNErwBl8k5uiDulHfUQjlm65
CXXnQQtVMscNVjzKRT6JZBtewqW0wwWJhrqUqEyOrQQg8yYlJvnfMTSy0WJu8483
HzmwfOUtzcE73Fr1Ab5wBBdNbfBpACa6oXDWhQchOqX+0qSSKl6Ques5VQ8KxPGQ
9QJqNetfNCaPOiHmlQIDAQABo4G5MIG2MB0GA1UdDgQWBBRw7g8Knu0JC+jQd58Q
fzrFn1cIvTAfBgNVHSMEGDAWgBRw7g8Knu0JC+jQd58QfzrFn1cIvTAPBgNVHRMB
Af8EBTADAQH/MDcGA1UdEQQwMC6CEHRlc3QuZXhhbXBsZS5jb22CFHd3dy50ZXN0
LmV4YW1wbGUuY29thwR/AAABMAsGA1UdDwQEAwIFoDAdBgNVHSUEFjAUBggrBgEF
BQcDAQYIKwYBBQUHAwIwDQYJKoZIhvcNAQELBQADggEBADH8L/RGhXIDA0fd9bzp
fiyx6/xvkSympGVmb38H/eTKfEX+eSgDl/tMtJ1KmffH/X8/Ort1dkpuhfizTskG
FeZjvl0+mE0N4CtqOqZ4RIQLYhpr6aCLikzw+IrSIQeisP3wCcnJ7E+GqS8jq/Oj
kzhArLnUJM6d7I8cl4srzFq/fYffcaaEilRS5hUEdg9sUP1NQOv0FB8FW7QOIyoD
vdLVIzYfnX37nwTOQuX7ib5NbVhQxu3oO9t2CHTx5UlShamOCk/TbTgTGrTZPCqa
dLSsb43PEQxE11zAMRw6DzJUvK1RGD6Soi+G1PIhw7CZIYoA1aZYSJXkA2BA/mAd
K7s=
-----END CERTIFICATE-----`
const VALID_CERT_INSIDE_VALIDITY = new Date('2026-08-01T00:00:00Z')

// Already-expired cert: CN=expired.example.com, O=Expired Org, C=US
// Valid 2025-01-01 to 2025-01-02 (expired over a year ago)
const EXPIRED_CERT_PEM = `-----BEGIN CERTIFICATE-----
MIIDYzCCAkugAwIBAgIURwiuVs+u5QsaVIaByfv45dbgX5UwDQYJKoZIhvcNAQEL
BQAwQTEcMBoGA1UEAwwTZXhwaXJlZC5leGFtcGxlLmNvbTEUMBIGA1UECgwLRXhw
aXJlZCBPcmcxCzAJBgNVBAYTAlVTMB4XDTI1MDEwMTAwMDAwMFoXDTI1MDEwMjAw
MDAwMFowQTEcMBoGA1UEAwwTZXhwaXJlZC5leGFtcGxlLmNvbTEUMBIGA1UECgwL
RXhwaXJlZCBPcmcxCzAJBgNVBAYTAlVTMIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8A
MIIBCgKCAQEAljeC/RiLgF0LilK1OavKSHd0x39eB/JAPMHCBMSsQwH1YewRQQd6
C8OGzbSx1ytwjYuSwMbI+frfV/nb4kZ2D+zvS5XDLeademPVhbDEodCOA+VF7dIo
cveXwTAFdXmeVt2WcARPtJwntHiDiwsl4kscKmU+o9e/kHtOsedNNbSbBnibgeTf
stryte8/o+Y1DfcWKS/xL6SHM5D7QoGy3ovU0bWQViZ4USk0QymDGVzYAVimPIyS
EddzhQHVrBuQMeXXVXjWRTBWl6vv601oMYDwd1NEYkpo0h02XVpxvdxqC9E3Hd4j
sKNTHGf0EIeexGuwfk0pDB57iKIQv9BTGwIDAQABo1MwUTAdBgNVHQ4EFgQUsdcV
KJY5GmW8FIvKVg9QBea/kjUwHwYDVR0jBBgwFoAUsdcVKJY5GmW8FIvKVg9QBea/
kjUwDwYDVR0TAQH/BAUwAwEB/zANBgkqhkiG9w0BAQsFAAOCAQEAXPKaQqhGQkt4
O5fGBhbq1ecImWut9KOo7mYxZBq2ym956xzdyi1NsCD3EMMh+xXbuRIPQEjdumDZ
WAFASvZeIhtVcfWEKrKJwTmU6tkw5ouE1BD6fCWS+3fjM/in33gstgj724WSvG2b
vneSK4vZ/GRT9VjhwBv+Uwucdokqgb9/An11/i4IBlLIBFqEfl7otxRWTdYLhek4
FY/2K9QWJpr0UqsMSo1WMfB/VcbYo9L12+porlYTSeAgcL8W6kIyQF8RVyMu7l/X
k41zjWrIgjAUj9LYipm4pBUjbpEp6hAwDXRcegK9LyIY3Q3nAUGmHAfzqBfFKHdP
MWAkWb7IFQ==
-----END CERTIFICATE-----`

test.describe('Certificate Decoder', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/tools/certificate-decoder')
    await expect(codeInput.byName(page, 'dialog-source').locator('.cm-editor')).toBeVisible({ timeout: 5000 })
  })

  test('renders tool with title and description', async ({ page }) => {
    await expect(card.title(page, 'Certificate Decoder')).toBeVisible()
    await expect(
      page.getByText(
        'Paste a PEM-encoded X.509 certificate to view its subject, issuer, validity, extensions, and more.',
      ),
    ).toBeVisible()
  })

  test('paste valid PEM certificate → Subject, Issuer, Serial Number, dates, algorithms displayed', async ({
    page,
  }) => {
    await codeInput.fill(page, 'dialog-source', VALID_CERT_PEM)

    await expect(output(page).getByText('test.example.com').first()).toBeVisible({ timeout: 5000 })
    await expect(output(page).getByText('Test Org').first()).toBeVisible()
    await expect(output(page).getByText('Serial Number')).toBeVisible()
    await expect(output(page).getByText('RSA 2048 bits')).toBeVisible()
    await expect(output(page).getByText('SHA-256 with RSA')).toBeVisible()
  })

  test('paste cert with SAN extension → extension values displayed', async ({ page }) => {
    await codeInput.fill(page, 'dialog-source', VALID_CERT_PEM)

    await expect(output(page).getByText('Subject Alternative Name')).toBeVisible({ timeout: 5000 })
    await expect(output(page).getByText(/DNS:test\.example\.com/)).toBeVisible()
    await expect(output(page).getByText(/DNS:www\.test\.example\.com/)).toBeVisible()
    await expect(output(page).getByText(/IP:127\.0\.0\.1/)).toBeVisible()
  })

  test('paste valid cert → Validity row reads valid, no notice', async ({ page }) => {
    // The fixture expires 2027-02-24; read the validity against a date inside it, not the real clock (#700).
    await page.clock.setFixedTime(VALID_CERT_INSIDE_VALIDITY)
    await codeInput.fill(page, 'dialog-source', VALID_CERT_PEM)

    await expect(output(page).getByText(/^Valid — expires/)).toBeVisible({ timeout: 5000 })
    await expect(status(page).getByRole('status')).toHaveCount(0)
  })

  test('paste expired cert → expiry notice in the status slot', async ({ page }) => {
    await codeInput.fill(page, 'dialog-source', EXPIRED_CERT_PEM)

    await expect(status(page).getByRole('status')).toContainText(/^Expired — expired \d+ days? ago/, { timeout: 5000 })
    await expect(output(page).getByText('expired.example.com').first()).toBeVisible()
  })

  test('paste invalid PEM → error in the status slot', async ({ page }) => {
    await codeInput.fill(page, 'dialog-source', 'this is not a certificate')

    await expect(status(page).getByRole('alert')).toHaveText(
      'Certificate format not recognized. Paste a PEM-encoded certificate (-----BEGIN CERTIFICATE-----)',
      { timeout: 3000 },
    )
  })

  test('click CopyButton for Subject → clipboard copy toast shown', async ({ page, context }) => {
    await context.grantPermissions(['clipboard-read', 'clipboard-write'])
    await codeInput.fill(page, 'dialog-source', VALID_CERT_PEM)

    await expect(output(page).getByText('test.example.com').first()).toBeVisible({ timeout: 5000 })
    await copyButton.byLabel(page, 'Subject').click()
    await expect(toast.copied(page)).toBeVisible({ timeout: 3000 })
  })

  test('mobile viewport (375px) responsiveness', async ({ page }) => {
    await page.setViewportSize({ height: 812, width: 375 })

    await expect(codeInput.byName(page, 'dialog-source').locator('.cm-editor')).toBeVisible()

    await codeInput.fill(page, 'dialog-source', VALID_CERT_PEM)
    await expect(output(page).getByText('test.example.com').first()).toBeVisible({ timeout: 5000 })
    await expect(output(page).getByText('RSA 2048 bits')).toBeVisible()
  })

  test('paste private key → security warning in the status slot', async ({ page }) => {
    const privateKey = `-----BEGIN RSA PRIVATE KEY-----
MIIEpAIBAAKCAQEA...fake...
-----END RSA PRIVATE KEY-----`

    await codeInput.fill(page, 'dialog-source', privateKey)

    await expect(status(page).getByRole('alert')).toHaveText(
      'This appears to be a private key. Only paste certificates for security.',
      { timeout: 3000 },
    )
  })
})
