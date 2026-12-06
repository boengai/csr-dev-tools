import type { ToolRegistryKey } from '../../src/types/constants/tool-registry'
import type { ToolJourneys } from './dioxus-journeys'

/**
 * The Dioxus spec filter (docs/ux/parity.md): one line per ported Tool, with
 * the spec files in `e2e/` that hold its journeys (`testMatch`) and the pattern
 * that picks its tests in those files (`grep`). For example:
 *
 *   'url-parser': { grep: /URL Parser/, testMatch: ['encoding-tools.spec.ts'] },
 *
 * A `port` PR adds its Tool's line, sorted by key, and changes nothing else
 * here (docs/quality/gates.md → "The Dioxus spec filter"). It is the one part
 * of the Dioxus run a `port` PR may change: dioxus-journeys.ts, which combines
 * the lines, and `playwright.dioxus.config.ts` are gate files.
 */
export const JOURNEYS: Partial<Record<ToolRegistryKey, ToolJourneys>> = {
  // One line per ported Tool, sorted by key.
  'aes-encrypt-decrypt': { grep: /AES Encrypt/, testMatch: ['crypto-tools.spec.ts'] },
  'aspect-ratio-calculator': { grep: /Aspect Ratio Calculator/, testMatch: ['aspect-ratio-calculator.spec.ts'] },
  'base64-codec': { grep: /Base64 Codec/, testMatch: ['encoding-tools.spec.ts'] },
  'base64-to-image': { grep: /Base64 to Image/, testMatch: ['image-tools.spec.ts'] },
  'box-shadow-generator': { grep: /Box Shadow Generator/, testMatch: ['css-tools.spec.ts'] },
  'certificate-decoder': { grep: /Certificate Decoder/, testMatch: ['certificate-decoder.spec.ts'] },
  'chmod-calculator': { grep: /Chmod Calculator/, testMatch: ['chmod-calculator.spec.ts', 'checkbox-focus.spec.ts'] },
  'color-converter': { grep: /Color Converter/, testMatch: ['color-converter.spec.ts'] },
  'color-palette-generator': { grep: /Color Palette Generator/, testMatch: ['color-palette-generator.spec.ts'] },
  'cron-expression-parser': { grep: /Cron Expression Parser/, testMatch: ['time-tools.spec.ts'] },
  'crontab-generator': { grep: /Crontab Generator/, testMatch: ['time-tools.spec.ts'] },
  'css-animation-builder': { grep: /CSS Animation Builder/, testMatch: ['css-tools-extended.spec.ts'] },
  'css-border-radius-generator': { grep: /Border Radius Generator/, testMatch: ['css-tools.spec.ts'] },
  'css-flexbox-playground': { grep: /CSS Flexbox Playground/, testMatch: ['css-tools-extended.spec.ts'] },
  'css-formatter': { grep: /CSS Formatter/, testMatch: ['code-tools-extended.spec.ts'] },
  'css-gradient-generator': { grep: /Gradient Generator/, testMatch: ['css-tools.spec.ts'] },
  'css-grid-playground': { grep: /CSS Grid Playground/, testMatch: ['css-tools-extended.spec.ts'] },
  'data-uri-generator': { grep: /Data URI Generator/, testMatch: ['data-uri-generator.spec.ts'] },
  'env-file-converter': { grep: /ENV File Converter/, testMatch: ['env-file-converter.spec.ts'] },
  'escaped-json-stringifier': { grep: /Escaped JSON Stringifier/, testMatch: ['escaped-json-stringifier.spec.ts'] },
  'favicon-generator': { grep: /Favicon Generator/, testMatch: ['image-tools.spec.ts'] },
  'graphql-schema-viewer': { grep: /GraphQL Schema Viewer/, testMatch: ['graphql-schema-viewer.spec.ts'] },
  'hash-generator': { grep: /Hash Generator/, testMatch: ['crypto-tools.spec.ts'] },
  'hmac-generator': { grep: /HMAC Generator/, testMatch: ['crypto-tools.spec.ts'] },
  'html-entity-converter': { grep: /HTML Entity Converter/, testMatch: ['html-entity-converter.spec.ts'] },
  'html-formatter': { grep: /HTML Formatter/, testMatch: ['code-tools-extended.spec.ts'] },
  'html-to-markdown-converter': { grep: /HTML to Markdown Converter/, testMatch: ['data-tools-extended.spec.ts'] },
  'http-status-codes': { grep: /HTTP Status Codes/, testMatch: ['data-tools.spec.ts'] },
  'image-color-picker': { grep: /Image Color Picker/, testMatch: ['image-tools.spec.ts'] },
  'image-compressor': { grep: /Image Compressor/, testMatch: ['image-tools.spec.ts'] },
  'image-converter': { grep: /Image Converter/, testMatch: ['image-tools.spec.ts', 'image-batch.spec.ts'] },
  'image-cropper': { grep: /Image Cropper/, testMatch: ['image-tools.spec.ts'] },
  'image-resizer': { grep: /Image Resizer/, testMatch: ['image-tools.spec.ts', 'image-batch.spec.ts'] },
  'image-to-base64': { grep: /Image to Base64/, testMatch: ['image-tools.spec.ts'] },
  'ip-subnet-calculator': { grep: /IP Subnet/, testMatch: ['ip-subnet-calculator.spec.ts', 'tabs-focus.spec.ts'] },
  'javascript-minifier': { grep: /JavaScript Minifier/, testMatch: ['code-tools-extended.spec.ts'] },
  'json-diff-checker': { grep: /Comparator journey \(JSON Diff\)/, testMatch: ['layout-journeys.spec.ts'] },
  'json-formatter': { grep: /JSON Formatter|ADR-0029/, testMatch: ['code-tools.spec.ts', 'layout-journeys.spec.ts'] },
  'json-schema-validator': { grep: /JSON Schema Validator/, testMatch: ['code-tools-extended.spec.ts'] },
  'json-to-csv-converter': { grep: /JSON to CSV/, testMatch: ['data-tools-extended.spec.ts'] },
  'json-to-toml-converter': { grep: /JSON to TOML/, testMatch: ['data-tools-extended.spec.ts'] },
  'json-to-typescript': { grep: /JSON to TypeScript/, testMatch: ['code-tools-extended.spec.ts'] },
  'json-to-xml-converter': { grep: /JSON to XML/, testMatch: ['data-tools-extended.spec.ts'] },
  'json-to-yaml-converter': { grep: /JSON to YAML|\(JSON ↔ YAML\)/, testMatch: ['data-tools-extended.spec.ts', 'layout-journeys.spec.ts'] },
  'jwt-decoder': { grep: /JWT Decoder/, testMatch: ['utility-tools.spec.ts'] },
  'lorem-ipsum-generator': { grep: /Lorem Ipsum Generator/, testMatch: ['utility-tools.spec.ts'] },
  'markdown-preview': { grep: /Markdown Preview/, testMatch: ['code-tools-extended.spec.ts'] },
  'markdown-table-generator': { grep: /Markdown Table Generator/, testMatch: ['code-tools.spec.ts'] },
  'number-base-converter': { grep: /Number Base Converter/, testMatch: ['data-tools-extended.spec.ts'] },
  'og-preview': { grep: /OG Preview/, testMatch: ['data-tools.spec.ts'] },
  'password-generator': { grep: /Password Gen|Slider/, testMatch: ['crypto-tools.spec.ts', 'slider-focus.spec.ts'] },
  'placeholder-image-generator': { grep: /Placeholder Image Gen/, testMatch: ['placeholder-image-generator.spec.ts'] },
  'protobuf-to-json': { grep: /Protobuf to JSON|existing protobuf-to-json/, testMatch: ['protobuf-codec.spec.ts', 'protobuf-to-json.spec.ts'] },
  'px-to-rem': { grep: /PX to REM/, testMatch: ['utility-tools.spec.ts'] },
  'qr-code-generator': { grep: /QR Code Generator/, testMatch: ['image-tools.spec.ts'] },
  'rsa-key-generator': { grep: /RSA Key Generator/, testMatch: ['rsa-key-generator.spec.ts'] },
  'sql-formatter': { grep: /SQL Formatter/, testMatch: ['code-tools-extended.spec.ts'] },
  'ssh-key-fingerprint': { grep: /SSH Key Fingerprint/, testMatch: ['ssh-key-fingerprint.spec.ts'] },
  'string-escape-unescape': { grep: /String Escape/, testMatch: ['select-focus.spec.ts', 'utility-tools.spec.ts'] },
  'svg-viewer': { grep: /SVG Viewer/, testMatch: ['image-tools.spec.ts'] },
  'text-case-converter': { grep: /Text Case Converter/, testMatch: ['text-tools.spec.ts'] },
  'text-diff-checker': { grep: /Text Diff Checker/, testMatch: ['utility-tools.spec.ts'] },
  'text-sort-dedupe': { grep: /Text Sort/, testMatch: ['text-tools.spec.ts'] },
  'timezone-converter': { grep: /Timezone Converter/, testMatch: ['timezone-converter.spec.ts'] },
  'unix-timestamp': { grep: /Unix Timestamp/, testMatch: ['time-tools.spec.ts'] },
  'url-encoder-decoder': { grep: /URL Encoder/, testMatch: ['encoding-tools.spec.ts'] },
  'url-parser': { grep: /URL Parser/, testMatch: ['encoding-tools.spec.ts'] },
  'user-agent-parser': { grep: /User Agent Parser/, testMatch: ['data-tools.spec.ts'] },
  'uuid-generator': { grep: /UUID Generator/, testMatch: ['utility-tools.spec.ts'] },
  'word-counter': { grep: /Word Counter/, testMatch: ['text-tools.spec.ts'] },
  'yaml-formatter': { grep: /YAML Formatter/, testMatch: ['yaml-formatter.spec.ts', 'checkbox-focus.spec.ts'] },
}
