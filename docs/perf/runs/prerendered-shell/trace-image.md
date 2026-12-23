base: 6 loads, shell: 6 loads

| ms since navigation start, median (min-max) | base | shell | change in the median |
| --- | --: | --: | --: |
| HTML received | 586 (583-587) | 594 (593-594) | +8 (1.4%) |
| Google Fonts stylesheet received | 1,286 (1,269-1,358) | 1,277 (1,269-1,334) | -9 (-0.7%) |
| `app.js` received | 1,420 (1,417-1,422) | 1,484 (1,468-1,493) | +64 (4.5%) |
| Own stylesheet received | 1,436 (1,434-1,438) | 1,500 (1,491-1,517) | +64 (4.4%) |
| **FCP** | 2,820 (2,816-2,828) | 1,544 (1,532-1,560) | -1,276 (-45.2%) |
| `app_bg.wasm` last byte | 2,732 (2,729-2,732) | 4,091 (4,083-4,107) | +1,359 (49.8%) |
| JSON Formatter module `.wasm` last byte | 3,940 (3,889-3,940) | 5,442 (5,434-5,458) | +1,502 (38.1%) |
| CodeMirror bridge received | 4,385 (4,334-4,393) | 5,879 (5,871-5,895) | +1,494 (34.1%) |
| **Ready** (the editor in the Tool surface) | 4,443 (4,395-4,449) | 5,937 (5,935-5,953) | +1,494 (33.6%) |
| **LCP** (the last candidate) | 4,464 (4,416-4,468) | 5,958 (5,956-5,976) | +1,494 (33.5%) |
| Ready minus FCP | 1,620 (1,579-1,633) | 4,394 (4,385-4,415) | 2,774 |

What is in `#root` at the FCP paint entry (first load of each build):
- base: 3 children, 9 characters of text, titles ["svg:","svg:","svg:","svg:","svg:","IMG:"]
- shell: 1 children, 9 characters of text, titles ["svg:","svg:","svg:","svg:","svg:","IMG:"]
