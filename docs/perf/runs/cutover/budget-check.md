### Budgets, mobile, medians of 15 (Dioxus against React, same session)

| Page | FCP ms (limit +5%) | LCP ms (+10%) | Ready ms (+5%) | Ready, repeat ms (+10%) | TBT ms (+50 ms) | CLS (0.01) | A11y / BP / SEO (not lower) | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| home | 3,250 → 3,664 (+12.7%) ❌ | 5,359 → 8,184 (+52.7%) ❌ | 5,207 → 7,944 (+52.6%) ❌ | 1,246 → 3,153 (+153.1%) ❌ | 38 → 0 (-38 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **MISS** |
| hash-generator | 3,007 → 3,084 (+2.6%) ✅ | 5,177 → 4,365 (-15.7%) ✅ | 5,064 → 4,028 (-20.4%) ✅ | 1,169 → 1,888 (+61.6%) ❌ | 39 → 0 (-39 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **MISS** |
| escaped-json-stringifier | 3,010 → 3,092 (+2.7%) ✅ | 5,546 → 4,632 (-16.5%) ✅ | 5,036 → 5,656 (+12.3%) ❌ | 1,214 → 2,525 (+108.0%) ❌ | 134 → 55 (-80 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **MISS** |
| image-converter | 3,016 → 3,090 (+2.4%) ✅ | 4,860 → 4,956 (+2.0%) ✅ | 4,553 → 4,627 (+1.6%) ✅ | 1,160 → 1,892 (+63.2%) ❌ | 0 → 0 (+0 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **MISS** |
| uuid-generator | 3,022 → 3,091 (+2.3%) ✅ | 6,458 → 4,515 (-30.1%) ✅ | 5,032 → 4,183 (-16.9%) ✅ | 1,177 → 1,896 (+61.1%) ❌ | 37 → 0 (-37 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **MISS** |
| json-diff-checker | 3,004 → 3,090 (+2.9%) ✅ | 5,504 → 4,551 (-17.3%) ✅ | 5,006 → 5,506 (+10.0%) ❌ | 1,223 → 2,539 (+107.7%) ❌ | 158 → 65 (-93 ms) ✅ | 0.000 (highest 0.000) ✅ | 96→96 / 100→100 / 100→100 ✅ | **MISS** |
| number-base-converter | 3,008 → 3,388 (+12.7%) ❌ | 5,033 → 3,694 (-26.6%) ✅ | 4,901 → 3,307 (-32.5%) ✅ | 1,169 → 1,333 (+13.9%) ❌ | 30 → 0 (-30 ms) ✅ | 0.000 (highest 0.000) ✅ | 100→100 / 100→100 / 100→100 ✅ | **MISS** |

Image Converter's React LCP spread stayed within 10%, so its pooled median is the reference (the "Noisy React runs" exception was not needed).

### Session checks

React run medians (a, b, c) and their spread, against twice the baseline noise (FCP 3.8%, LCP 10%, Ready 1.8%, repeat 9.6%):

| Page | FCP spread | LCP spread | Ready spread | Repeat spread |
| --- | --: | --: | --: | --: |
| home | 1.2% | 0.7% | 0.1% | 4.4% |
| hash-generator | 1.3% | 1.4% | 0.5% | 3.1% |
| escaped-json-stringifier | 1.2% | 1.9% | 0.2% | 1.2% |
| image-converter | 2.0% | 4.9% | 0.7% | 2.9% |
| uuid-generator | 1.7% | 1.4% | 0.6% | 1.3% |
| json-diff-checker | 0.7% | 0.5% | 1.1% | 1.4% |
| number-base-converter | 0.6% | 1.1% | 0.6% | 2.9% |

Pooled mobile CPU index (Lighthouse benchmarkIndex), must differ by at most 5%:

| Page | React | Dioxus | Difference |
| --- | --: | --: | --: |
| home | 3,144 | 3,181 | 1.2% |
| hash-generator | 3,118 | 3,199 | 2.6% |
| escaped-json-stringifier | 3,177 | 3,159 | 0.6% |
| image-converter | 3,154 | 3,148 | 0.2% |
| uuid-generator | 3,198 | 3,109 | 2.9% |
| json-diff-checker | 3,156 | 3,187 | 1.0% |
| number-base-converter | 3,183 | 3,174 | 0.3% |

**Session counts** (CPU index within 5% on every page, and no React number over twice its baseline noise except Image Converter's LCP; power and sleep are not checked here).
Noisy React numbers: none
CPU index over 5%: none
Misses: 
- home FCP +12.7% (limit +5%)
- home LCP +52.7% (limit +10%)
- home Ready +52.6% (limit +5%)
- home Ready, repeat +153.1% (limit +10%)
- hash-generator Ready, repeat +61.6% (limit +10%)
- escaped-json-stringifier Ready +12.3% (limit +5%)
- escaped-json-stringifier Ready, repeat +108.0% (limit +10%)
- image-converter Ready, repeat +63.2% (limit +10%)
- uuid-generator Ready, repeat +61.1% (limit +10%)
- json-diff-checker Ready +10.0% (limit +5%)
- json-diff-checker Ready, repeat +107.7% (limit +10%)
- number-base-converter FCP +12.7% (limit +5%)
- number-base-converter Ready, repeat +13.9% (limit +10%)

### Each miss, run by run (run medians of 5, runs a, b, c)

| Page | Metric | React a / b / c | Dioxus a / b / c | Dioxus over React, per run | Limit |
| --- | --- | --- | --- | --- | --- |
| home | FCP | 3,262 / 3,233 / 3,224 | 3,664 / 3,645 / 3,680 | +12.3% / +12.7% / +14.1% | +5% |
| home | LCP | 5,374 / 5,337 / 5,337 | 8,201 / 8,164 / 8,219 | +52.6% / +53.0% / +54.0% | +10% |
| home | Ready | 5,213 / 5,206 / 5,206 | 7,918 / 7,944 / 7,960 | +51.9% / +52.6% / +52.9% | +5% |
| home | Ready, repeat | 1,257 / 1,224 / 1,205 | 3,153 / 3,140 / 3,200 | +150.8% / +156.6% / +165.6% | +10% |
| hash-generator | Ready, repeat | 1,190 / 1,163 / 1,154 | 1,887 / 1,880 / 1,901 | +58.6% / +61.7% / +64.7% | +10% |
| escaped-json-stringifier | Ready | 5,040 / 5,033 / 5,045 | 5,662 / 5,642 / 5,691 | +12.3% / +12.1% / +12.8% | +5% |
| escaped-json-stringifier | Ready, repeat | 1,214 / 1,213 / 1,227 | 2,518 / 2,494 / 2,572 | +107.4% / +105.7% / +109.6% | +10% |
| image-converter | Ready, repeat | 1,174 / 1,157 / 1,141 | 1,892 / 1,886 / 1,906 | +61.2% / +63.0% / +67.1% | +10% |
| uuid-generator | Ready, repeat | 1,187 / 1,172 / 1,177 | 1,896 / 1,891 / 1,922 | +59.8% / +61.3% / +63.4% | +10% |
| json-diff-checker | Ready | 5,016 / 5,036 / 4,982 | 5,506 / 5,499 / 5,532 | +9.8% / +9.2% / +11.0% | +5% |
| json-diff-checker | Ready, repeat | 1,223 / 1,229 / 1,212 | 2,532 / 2,527 / 2,566 | +107.1% / +105.7% / +111.8% | +10% |
| number-base-converter | FCP | 3,019 / 3,002 / 3,003 | 3,398 / 3,376 / 3,391 | +12.5% / +12.5% / +12.9% | +5% |
| number-base-converter | Ready, repeat | 1,187 / 1,154 / 1,169 | 1,338 / 1,317 / 1,343 | +12.7% / +14.1% / +14.8% | +10% |
