base: 10 loads, shell: 10 loads

| ms since navigation start, median (min-max) | base | shell | change in the median |
| --- | --: | --: | --: |
| HTML received | 586 (585-587) | 594 (593-595) | +8 (1.4%) |
| Google Fonts stylesheet received | 1,282 (1,270-1,350) | 1,270 (1,254-1,342) | -12 (-0.9%) |
| `app.js` received | 1,421 (1,420-1,429) | 1,421 (1,420-1,429) | +0 (0.0%) |
| Own stylesheet received | 1,437 (1,435-1,445) | 1,437 (1,436-1,445) | -0 (-0.0%) |
| **FCP** | 2,756 (2,748-4,100) | 1,456 (1,452-1,464) | -1,300 (-47.2%) |
| `app_bg.wasm` last byte | 2,728 (2,723-4,068) | 2,820 (2,818-4,163) | +92 (3.4%) |
| JSON Formatter module `.wasm` last byte | 3,881 (3,557-3,988) | 4,019 (3,598-4,043) | +139 (3.6%) |
| CodeMirror bridge received | 4,297 (3,994-4,433) | 4,464 (4,035-4,489) | +167 (3.9%) |
| **Ready** (the editor in the Tool surface) | 4,314 (4,098-4,448) | 4,480 (4,195-4,509) | +166 (3.8%) |
| **LCP** (the last candidate) | 4,418 (4,228-4,456) | 4,488 (4,204-4,516) | +70 (1.6%) |
| Ready minus FCP | 1,558 (6-1,700) | 3,020 (2,736-3,049) | 1,462 |

What is in `#root` at the FCP paint entry (first load of each build):
- base: 3 children, 9 characters of text, titles ["svg:","svg:","svg:","svg:","svg:","IMG:"]
- shell: 1 children, 9 characters of text, titles ["svg:","svg:","svg:","svg:","svg:","IMG:"]
