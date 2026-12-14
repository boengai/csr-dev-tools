### Budgets, mobile, medians of 15 (Dioxus against React, same session)

| Page | FCP ms (limit +5%) | LCP ms (+10%) | Ready ms (+5%) | Ready, repeat ms (+10%) | TBT ms (+50 ms) | CLS (0.01) | A11y / BP / SEO (not lower) | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| home | 3,192 → 2,996 (-6.1%) ✅ | 5,294 → 4,770 (-9.9%) ✅ | 5,193 → 4,461 (-14.1%) ✅ | 1,195 → 811 (-32.1%) ✅ | 28 → 0 (-28 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |
| hash-generator | 2,973 → 3,004 (+1.1%) ✅ | 5,129 → 3,633 (-29.2%) ✅ | 5,030 → 3,332 (-33.8%) ✅ | 1,135 → 785 (-30.8%) ✅ | 25 → 0 (-25 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| escaped-json-stringifier | 2,965 → 3,000 (+1.2%) ✅ | 5,463 → 4,564 (-16.4%) ✅ | 5,019 → 4,361 (-13.1%) ✅ | 1,172 → 855 (-27.1%) ✅ | 82 → 37 (-45 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| image-converter | 2,972 → 3,006 (+1.2%) ✅ | 4,839 → 4,330 (-10.5%) ✅ | 4,524 → 4,025 (-11.0%) ✅ | 1,126 → 790 (-29.9%) ✅ | 0 → 0 (+0 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |
| uuid-generator | 2,986 → 3,002 (+0.5%) ✅ | 6,335 → 3,632 (-42.7%) ✅ | 4,985 → 3,467 (-30.5%) ✅ | 1,140 → 793 (-30.5%) ✅ | 22 → 0 (-22 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| json-diff-checker | 2,971 → 3,007 (+1.2%) ✅ | 5,427 → 4,429 (-18.4%) ✅ | 4,956 → 4,301 (-13.2%) ✅ | 1,167 → 870 (-25.5%) ✅ | 106 → 51 (-55 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| number-base-converter | 2,961 → 3,012 (+1.7%) ✅ | 4,940 → 3,602 (-27.1%) ✅ | 4,852 → 3,249 (-33.0%) ✅ | 1,124 → 781 (-30.5%) ✅ | 17 → 0 (-17 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |

Image Converter's React LCP spread stayed within 10%, so its pooled median is the reference (the "Noisy React runs" exception was not needed).

### Session checks

React run medians (a, b, c) and their spread, against twice the baseline noise (FCP 3.8%, LCP 10%, Ready 1.8%, repeat 9.6%):

| Page | FCP spread | LCP spread | Ready spread | Repeat spread |
| --- | --: | --: | --: | --: |
| home | 0.1% | 0.4% | 0.1% | 0.5% |
| hash-generator | 0.1% | 0.5% | 0.1% | 0.7% |
| escaped-json-stringifier | 0.1% | 0.2% | 0.3% | 0.4% |
| image-converter | 0.5% | 5.5% | 0.1% | 0.7% |
| uuid-generator | 0.1% | 0.2% | 0.1% | 0.3% |
| json-diff-checker | 0.7% | 0.6% | 0.2% | 1.9% |
| number-base-converter | 0.3% | 0.8% | 0.2% | 1.6% |

Pooled mobile CPU index (Lighthouse benchmarkIndex), must differ by at most 5%:

| Page | React | Dioxus | Difference |
| --- | --: | --: | --: |
| home | 3,380 | 3,366 | 0.4% |
| hash-generator | 3,390 | 3,371 | 0.6% |
| escaped-json-stringifier | 3,388 | 3,367 | 0.6% |
| image-converter | 3,391 | 3,392 | 0.0% |
| uuid-generator | 3,388 | 3,353 | 1.0% |
| json-diff-checker | 3,390 | 3,350 | 1.2% |
| number-base-converter | 3,390 | 3,376 | 0.4% |

**Session counts** (CPU index within 5% on every page, and no React number over twice its baseline noise except Image Converter's LCP; power and sleep are not checked here).
Noisy React numbers: none
CPU index over 5%: none
Misses: none
