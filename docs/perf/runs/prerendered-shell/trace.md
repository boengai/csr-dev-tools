base: 10 loads, shell: 10 loads

| ms since navigation start, median (min-max) | base | shell | change in the median |
| --- | --: | --: | --: |
| HTML received | 586 (584-590) | 594 (594-598) | +8 (1.4%) |
| Google Fonts stylesheet received | 1,288 (1,263-1,492) | 1,278 (1,262-1,318) | -11 (-0.8%) |
| `app.js` received | 1,420 (1,413-1,425) | 1,421 (1,420-1,421) | +1 (0.1%) |
| Own stylesheet received | 1,437 (1,427-1,441) | 1,437 (1,436-1,437) | +0 (0.0%) |
| **FCP** | 2,824 (2,816-2,844) | 1,480 (1,472-1,488) | -1,344 (-47.6%) |
| `app_bg.wasm` last byte | 2,732 (2,729-2,736) | 2,827 (2,780-2,828) | +95 (3.5%) |
| JSON Formatter module `.wasm` last byte | 3,931 (3,916-3,940) | 3,996 (3,861-4,003) | +64 (1.6%) |
| CodeMirror bridge received | 4,377 (4,369-4,385) | 4,445 (4,306-4,473) | +68 (1.5%) |
| **Ready** (the editor in the Tool surface) | 4,435 (4,427-4,451) | 4,499 (4,366-4,540) | +64 (1.4%) |
| **LCP** (the last candidate) | 4,456 (4,448-4,472) | 4,520 (4,388-4,560) | +64 (1.4%) |
| Ready minus FCP | 1,609 (1,595-1,631) | 3,026 (2,890-3,060) | 1,416 |

What is in `#root` at the FCP paint entry (first load of each build):
- base: 3 children, 9 characters of text, titles ["svg:","svg:","svg:","svg:","svg:","IMG:"]
- shell: 1 children, 9 characters of text, titles ["svg:","svg:","svg:","svg:","svg:","IMG:"]
