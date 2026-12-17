### Budgets, mobile, medians of 15 (Dioxus against React, same session)

| Page | FCP ms (limit +5%) | LCP ms (+10%) | Ready ms (+5%) | Ready, repeat ms (+10%) | TBT ms (+50 ms) | CLS (0.01) | A11y / BP / SEO (not lower) | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| home | 3,191 → 3,099 (-2.9%) ✅ | 5,285 → 4,865 (-8.0%) ✅ | 5,186 → 4,565 (-12.0%) ✅ | 1,181 → 805 (-31.8%) ✅ | 28 → 0 (-28 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |
| hash-generator | 2,963 → 3,104 (+4.8%) ✅ | 5,128 → 3,736 (-27.1%) ✅ | 5,013 → 3,434 (-31.5%) ✅ | 1,126 → 780 (-30.7%) ✅ | 28 → 0 (-28 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| escaped-json-stringifier | 2,962 → 3,097 (+4.6%) ✅ | 5,469 → 4,665 (-14.7%) ✅ | 5,008 → 4,477 (-10.6%) ✅ | 1,159 → 850 (-26.6%) ✅ | 86 → 38 (-47 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| image-converter | 2,964 → 3,111 (+5.0%) ✅ | 4,843 → 4,445 (-8.2%) ✅ | 4,512 → 4,134 (-8.4%) ✅ | 1,120 → 785 (-29.9%) ✅ | 0 → 0 (+0 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |
| uuid-generator | 2,971 → 3,107 (+4.6%) ✅ | 6,326 → 3,739 (-40.9%) ✅ | 4,976 → 3,578 (-28.1%) ✅ | 1,135 → 788 (-30.6%) ✅ | 22 → 0 (-22 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| json-diff-checker | 2,969 → 3,092 (+4.1%) ✅ | 5,426 → 4,509 (-16.9%) ✅ | 4,938 → 4,406 (-10.8%) ✅ | 1,162 → 863 (-25.7%) ✅ | 115 → 50 (-64 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| number-base-converter | 2,956 → 3,098 (+4.8%) ✅ | 4,923 → 3,699 (-24.8%) ✅ | 4,839 → 3,364 (-30.5%) ✅ | 1,118 → 776 (-30.6%) ✅ | 18 → 0 (-18 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |

Image Converter's React LCP spread stayed within 10%, so its pooled median is the reference (the "Noisy React runs" exception was not needed).

### Session checks

React run medians (a, b, c) and their spread, against twice the baseline noise (FCP 3.8%, LCP 10%, Ready 1.8%, repeat 9.6%):

| Page | FCP spread | LCP spread | Ready spread | Repeat spread |
| --- | --: | --: | --: | --: |
| home | 0.5% | 0.1% | 0.2% | 0.6% |
| hash-generator | 0.8% | 1.4% | 0.1% | 0.7% |
| escaped-json-stringifier | 0.4% | 0.4% | 0.4% | 1.3% |
| image-converter | 0.4% | 0.3% | 0.1% | 1.2% |
| uuid-generator | 0.6% | 0.0% | 0.3% | 0.8% |
| json-diff-checker | 0.5% | 0.2% | 0.2% | 1.8% |
| number-base-converter | 0.7% | 0.3% | 0.2% | 0.4% |

Pooled mobile CPU index (Lighthouse benchmarkIndex), must differ by at most 5%:

| Page | React | Dioxus | Difference |
| --- | --: | --: | --: |
| home | 3,387 | 3,370 | 0.5% |
| hash-generator | 3,375 | 3,394 | 0.5% |
| escaped-json-stringifier | 3,384 | 3,382 | 0.1% |
| image-converter | 3,377 | 3,387 | 0.3% |
| uuid-generator | 3,382 | 3,381 | 0.0% |
| json-diff-checker | 3,399 | 3,388 | 0.3% |
| number-base-converter | 3,387 | 3,387 | 0.0% |

**Session counts** (CPU index within 5% on every page, and no React number over twice its baseline noise except Image Converter's LCP; power and sleep are not checked here).
Noisy React numbers: none
CPU index over 5%: none
Misses: none
