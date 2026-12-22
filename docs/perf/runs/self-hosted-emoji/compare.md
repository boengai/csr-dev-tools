before: before 1204, before 1204; 2 files; after: 2 files

### Mobile (slow 4G): FCP and LCP, ms

| Page | FCP before | FCP after | FCP change | LCP before | LCP after | LCP change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 2,854 (2,846-2,874) | 2,876 (2,858-2,890) | 22 (0.8%) | 5,231 (4,581-5,258) | 4,689 (4,675-4,712) | -542 (-10.4%) |
| hash-generator | 2,871 (2,847-2,884) | 2,893 (2,870-2,907) | 22 (0.8%) | 3,515 (3,493-3,529) | 3,541 (3,499-3,556) | 26 (0.7%) |
| escaped-json-stringifier | 2,871 (2,855-2,892) | 2,884 (2,868-2,900) | 13 (0.5%) | 4,671 (4,650-4,691) | 4,642 (4,619-4,662) | -29 (-0.6%) |

### Mobile (slow 4G): Ready and First result, ms

| Page | Ready before | Ready after | Ready change | First result before | First result after | First result change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 4,905 (4,351-4,910) | 4,830 (4,821-4,831) | -75 (-1.5%) | 6,756 (6,394-6,759) | 6,209 (6,192-6,212) | -548 (-8.1%) |
| hash-generator | 3,166 (3,163-3,167) | 3,190 (3,179-3,208) | 24 (0.7%) | 3,555 (3,552-3,566) | 3,582 (3,566-3,603) | 27 (0.8%) |
| escaped-json-stringifier | 4,558 (4,543-4,567) | 4,582 (4,574-4,587) | 24 (0.5%) | 4,979 (4,966-4,992) | 4,996 (4,990-5,011) | 17 (0.3%) |

### Mobile (slow 4G): repeat load and Speed Index, ms; TBT

| Page | Ready, repeat before | Ready, repeat after | Ready, repeat change | Speed Index before | Speed Index after | Speed Index change | TBT before | TBT after | TBT change |
| --- | --: | --: | --: | --: | --: | --: | --: | --: | --: |
| home | 808 (797-810) | 806 (800-814) | -2 (-0.3%) | 3,692 (3,373-3,721) | 3,657 (3,634-3,714) | -34 (-0.9%) | 0 (0-0) | 0 (0-0) | 0 (NaN%) |
| hash-generator | 784 (778-790) | 786 (781-806) | 2 (0.3%) | 2,819 (2,800-2,834) | 2,837 (2,805-2,854) | 18 (0.6%) | 0 (0-0) | 0 (0-0) | 0 (NaN%) |
| escaped-json-stringifier | 856 (849-863) | 868 (854-879) | 11 (1.3%) | 3,542 (3,516-3,569) | 3,532 (3,507-3,552) | -10 (-0.3%) | 38 (35-42) | 38 (36-41) | -0 (-0.8%) |

### Desktop (dense 4G), ms

| Page | FCP before | FCP after | FCP change | LCP before | LCP after | LCP change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 605 (601-643) | 625 (604-634) | 20 (3.3%) | 1,249 (1,155-1,277) | 1,253 (1,229-1,284) | 4 (0.3%) |
| hash-generator | 621 (606-637) | 614 (608-637) | -7 (-1.1%) | 828 (808-1,007) | 823 (809-923) | -5 (-0.5%) |
| escaped-json-stringifier | 610 (605-633) | 616 (610-639) | 6 (1.0%) | 1,040 (1,004-1,056) | 1,030 (1,018-1,052) | -11 (-1.0%) |

### CPU index (Lighthouse benchmarkIndex)

| Page | mobile before | mobile after | mobile change | desktop before | desktop after | desktop change |
| --- | --: | --: | --: | --: | --: | --: |
| home | 3,441 (3,404-3,474) | 3,461 (3,442-3,501) | 20 (0.6%) | 3,443 (3,367-3,470) | 3,444 (3,421-3,479) | 0 (0.0%) |
| hash-generator | 3,440 (3,385-3,470) | 3,449 (3,402-3,505) | 9 (0.3%) | 3,431 (3,402-3,491) | 3,442 (3,368-3,512) | 11 (0.3%) |
| escaped-json-stringifier | 3,461 (3,393-3,486) | 3,457 (3,406-3,479) | -4 (-0.1%) | 3,451 (3,418-3,482) | 3,430 (3,391-3,472) | -20 (-0.6%) |

### Run medians (mobile FCP, ready)

- before home: FCP 2868 / 2849; ready 4909 / 4902
- before hash-generator: FCP 2871 / 2871; ready 3166 / 3165
- before escaped-json-stringifier: FCP 2856 / 2879; ready 4567 / 4552
- after home: FCP 2876 / 2876; ready 4829 / 4830
- after hash-generator: FCP 2877 / 2894; ready 3189 / 3190
- after escaped-json-stringifier: FCP 2891 / 2878; ready 4582 / 4582
