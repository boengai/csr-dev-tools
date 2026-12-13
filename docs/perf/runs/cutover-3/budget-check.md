### Budgets, mobile, medians of 15 (Dioxus against React, same session)

| Page | FCP ms (limit +5%) | LCP ms (+10%) | Ready ms (+5%) | Ready, repeat ms (+10%) | TBT ms (+50 ms) | CLS (0.01) | A11y / BP / SEO (not lower) | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| home | 3,206 → 3,124 (-2.6%) ✅ | 5,326 → 4,899 (-8.0%) ✅ | 5,204 → 4,584 (-11.9%) ✅ | 1,226 → 851 (-30.6%) ✅ | 39 → 0 (-39 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |
| hash-generator | 2,998 → 3,134 (+4.5%) ✅ | 5,216 → 3,769 (-27.7%) ✅ | 5,042 → 3,455 (-31.5%) ✅ | 1,165 → 824 (-29.3%) ✅ | 36 → 0 (-36 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| escaped-json-stringifier | 2,989 → 3,137 (+5.0%) ✅ | 5,527 → 4,697 (-15.0%) ✅ | 5,043 → 4,497 (-10.8%) ✅ | 1,207 → 907 (-24.9%) ✅ | 118 → 55 (-62 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| image-converter | 2,986 → 3,138 (+5.1%) ❌ | 4,875 → 4,445 (-8.8%) ✅ | 4,527 → 4,146 (-8.4%) ✅ | 1,153 → 821 (-28.8%) ✅ | 0 → 0 (+0 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **MISS** |
| uuid-generator | 2,997 → 3,130 (+4.5%) ✅ | 6,392 → 3,764 (-41.1%) ✅ | 5,007 → 3,590 (-28.3%) ✅ | 1,169 → 822 (-29.7%) ✅ | 32 → 0 (-32 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| json-diff-checker | 2,985 → 3,128 (+4.8%) ✅ | 5,464 → 4,560 (-16.6%) ✅ | 4,978 → 4,432 (-11.0%) ✅ | 1,199 → 920 (-23.3%) ✅ | 134 → 70 (-64 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **pass** |
| number-base-converter | 2,992 → 3,134 (+4.7%) ✅ | 4,984 → 3,721 (-25.3%) ✅ | 4,869 → 3,377 (-30.7%) ✅ | 1,155 → 807 (-30.2%) ✅ | 25 → 0 (-25 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **pass** |

Image Converter's React LCP spread stayed within 10%, so its pooled median is the reference (the "Noisy React runs" exception was not needed).

### Session checks

React run medians (a, b, c) and their spread, against twice the baseline noise (FCP 3.8%, LCP 10%, Ready 1.8%, repeat 9.6%):

| Page | FCP spread | LCP spread | Ready spread | Repeat spread |
| --- | --: | --: | --: | --: |
| home | 0.7% | 1.3% | 0.4% | 2.5% |
| hash-generator | 0.2% | 2.5% | 0.7% | 1.3% |
| escaped-json-stringifier | 1.3% | 1.4% | 0.5% | 3.6% |
| image-converter | 1.1% | 7.2% | 0.2% | 0.8% |
| uuid-generator | 0.7% | 0.8% | 0.2% | 1.6% |
| json-diff-checker | 1.0% | 1.0% | 0.2% | 2.4% |
| number-base-converter | 0.6% | 0.6% | 0.3% | 3.0% |

Pooled mobile CPU index (Lighthouse benchmarkIndex), must differ by at most 5%:

| Page | React | Dioxus | Difference |
| --- | --: | --: | --: |
| home | 3,297 | 3,257 | 1.2% |
| hash-generator | 3,286 | 3,244 | 1.3% |
| escaped-json-stringifier | 3,242 | 3,211 | 1.0% |
| image-converter | 3,282 | 3,241 | 1.2% |
| uuid-generator | 3,280 | 3,274 | 0.2% |
| json-diff-checker | 3,281 | 3,149 | 4.2% |
| number-base-converter | 3,273 | 3,251 | 0.7% |

**Session counts** (CPU index within 5% on every page, and no React number over twice its baseline noise except Image Converter's LCP; power and sleep are not checked here).
Noisy React numbers: none
CPU index over 5%: none
Misses: 
- image-converter FCP +5.1% (limit +5%)

### Each miss, run by run (run medians of 5, runs a, b, c)

| Page | Metric | React a / b / c | Dioxus a / b / c | Dioxus over React, per run | Limit |
| --- | --- | --- | --- | --- | --- |
| image-converter | FCP | 2,985 / 2,969 / 3,002 | 3,124 / 3,145 / 3,144 | +4.7% / +5.9% / +4.7% | +5% |
