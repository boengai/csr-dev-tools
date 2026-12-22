before: after 2341677e br4; 1 files; after: 1 files

### Mobile (slow 4G): FCP and LCP, ms

| Page | FCP before | FCP after | FCP change | LCP before | LCP after | LCP change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 2,849 (2,837-2,871) | 2,578 (2,575-2,601) | -271 (-9.5%) | 5,234 (5,212-5,247) | 4,710 (4,675-4,758) | -524 (-10.0%) |
| hash-generator | 2,864 (2,858-2,882) | 2,586 (2,581-2,603) | -277 (-9.7%) | 3,512 (3,506-3,518) | 3,245 (3,220-3,253) | -267 (-7.6%) |
| escaped-json-stringifier | 2,876 (2,871-2,891) | 2,585 (2,573-2,596) | -291 (-10.1%) | 4,669 (4,645-4,689) | 4,242 (4,205-4,245) | -427 (-9.1%) |

### Mobile (slow 4G): Ready and First result, ms

| Page | Ready before | Ready after | Ready change | First result before | First result after | First result change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 4,908 (4,894-4,917) | 4,370 (4,360-4,378) | -539 (-11.0%) | 6,757 (6,755-6,762) | 6,210 (6,194-6,219) | -547 (-8.1%) |
| hash-generator | 3,166 (3,163-3,168) | 2,887 (2,885-2,887) | -279 (-8.8%) | 3,558 (3,547-3,562) | 3,277 (3,274-3,280) | -281 (-7.9%) |
| escaped-json-stringifier | 4,559 (4,513-4,559) | 4,059 (4,039-4,066) | -500 (-11.0%) | 4,979 (4,924-4,983) | 4,485 (4,449-4,490) | -494 (-9.9%) |

### Mobile (slow 4G): repeat load and Speed Index, ms; TBT

| Page | Ready, repeat before | Ready, repeat after | Ready, repeat change | Speed Index before | Speed Index after | Speed Index change | TBT before | TBT after | TBT change |
| --- | --: | --: | --: | --: | --: | --: | --: | --: | --: |
| home | 803 (801-805) | 807 (803-810) | 3 (0.4%) | 3,688 (3,670-3,700) | 3,357 (3,347-3,391) | -331 (-9.0%) | 0 (0-0) | 0 (0-0) | 0 (NaN%) |
| hash-generator | 786 (782-790) | 785 (774-808) | -1 (-0.1%) | 2,820 (2,811-2,824) | 2,621 (2,602-2,630) | -199 (-7.1%) | 0 (0-0) | 0 (0-0) | 0 (NaN%) |
| escaped-json-stringifier | 855 (850-868) | 857 (854-866) | 2 (0.2%) | 3,539 (3,533-3,552) | 3,228 (3,213-3,246) | -311 (-8.8%) | 38 (36-40) | 35 (34-37) | -3 (-8.2%) |

### Desktop (dense 4G), ms

| Page | FCP before | FCP after | FCP change | LCP before | LCP after | LCP change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 615 (603-626) | 568 (561-595) | -47 (-7.6%) | 1,265 (1,236-1,285) | 1,186 (1,144-1,204) | -79 (-6.3%) |
| hash-generator | 613 (607-627) | 565 (564-594) | -48 (-7.9%) | 820 (812-838) | 778 (770-797) | -43 (-5.2%) |
| escaped-json-stringifier | 611 (609-628) | 588 (564-592) | -23 (-3.8%) | 1,035 (1,018-1,052) | 981 (958-988) | -55 (-5.3%) |

### CPU index (Lighthouse benchmarkIndex)

| Page | mobile before | mobile after | mobile change | desktop before | desktop after | desktop change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 3,464 (3,439-3,491) | 3,457 (3,438-3,500) | -6 (-0.2%) | 3,456 (3,431-3,485) | 3,463 (3,431-3,506) | 8 (0.2%) |
| hash-generator | 3,460 (3,441-3,482) | 3,472 (3,426-3,477) | 12 (0.3%) | 3,459 (3,449-3,488) | 3,454 (3,416-3,491) | -5 (-0.1%) |
| escaped-json-stringifier | 3,467 (3,455-3,487) | 3,443 (3,420-3,463) | -24 (-0.7%) | 3,441 (3,370-3,471) | 3,450 (3,443-3,455) | 10 (0.3%) |

### Run medians (mobile FCP, ready)

- before home: FCP 2849; ready 4908
- before hash-generator: FCP 2864; ready 3166
- before escaped-json-stringifier: FCP 2876; ready 4559
- after home: FCP 2578; ready 4370
- after hash-generator: FCP 2586; ready 2887
- after escaped-json-stringifier: FCP 2585; ready 4059
