### Lighthouse, mobile

| Page | Build | Performance | Accessibility | Best practices | SEO | FCP ms | LCP ms | TBT ms | CLS | Speed Index ms | CPU index |
| --- | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: |
| home | React b23d97fd, as shipped | 69 (67-70) | 100 | 100 | 100 | 3,289 (3,288-3,545) | 6,403 (6,077-6,702) | 47 (46-61) | 0.000 | 4,389 (4,367-4,758) | 2,999 (2,813-3,051) |
| home | Dioxus e1eeb95a, as shipped | 62 (55-63) | 100 | 100 | 100 | 3,692 (3,681-16,757) | 9,074 (9,055-17,077) | 0 | 0.000 | 6,263 (5,822-16,951) | 2,975 (2,962-3,019) |
| home | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 64 | 100 | 100 | 100 | 3,676 (3,652-3,685) | 8,214 (8,186-8,218) | 0 | 0.000 | 5,394 (5,374-5,567) | 3,086 (3,046-10,056) |
| hash-generator | React b23d97fd, as shipped | 70 (69-70) | 96 | 100 | 100 | 3,044 (3,041-3,111) | 5,977 (5,902-6,309) | 53 (47-55) | 0.000 | 4,717 (4,656-4,731) | 2,900 (2,881-3,042) |
| hash-generator | Dioxus e1eeb95a, as shipped | 76 (65-78) | 96 | 100 | 100 | 3,127 (3,123-5,445) | 4,757 (4,446-5,744) | 0 | 0.000 | 3,675 (3,475-5,633) | 2,979 (2,867-3,027) |
| hash-generator | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 78 (77-79) | 96 | 100 | 100 | 3,094 (3,079-3,242) | 4,395 (4,365-4,556) | 0 (0-5) | 0.000 | 3,411 (3,391-3,525) | 2,883 (2,571-2,917) |
| escaped-json-stringifier | React b23d97fd, as shipped | 67 (67-69) | 96 | 100 | 100 | 3,083 (3,015-3,090) | 6,341 (6,222-6,348) | 170 (131-179) | 0.000 | 4,613 (4,518-4,670) | 2,955 (2,908-3,120) |
| escaped-json-stringifier | Dioxus e1eeb95a, as shipped | 70 (55-73) | 96 | 100 | 100 | 3,250 (3,098-14,326) | 5,368 (5,225-14,326) | 70 (0-144) | 0.000 | 4,479 (4,346-14,358) | 3,036 (2,842-3,113) |
| escaped-json-stringifier | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 76 (76-77) | 96 | 100 | 100 | 3,121 (3,086-3,136) | 4,642 (4,627-4,656) | 69 (55-99) | 0.000 | 3,814 (3,802-3,818) | 3,017 (2,592-3,313) |
| image-converter | React b23d97fd, as shipped | 74 (74-77) | 100 | 100 | 100 | 3,055 (3,048-3,067) | 5,038 (4,514-5,042) | 0 | 0.000 | 4,150 (3,981-4,151) | 3,003 (2,744-3,111) |
| image-converter | Dioxus e1eeb95a, as shipped | 70 (70-71) | 100 | 100 | 100 | 3,127 (3,105-3,822) | 5,902 (5,130-5,905) | 0 | 0.000 | 4,773 (4,760-4,786) | 3,045 (2,527-3,142) |
| image-converter | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 74 | 100 | 100 | 100 | 3,110 (3,106-3,114) | 4,977 (4,964-4,978) | 0 | 0.000 | 4,111 (4,102-4,114) | 2,944 (2,709-2,969) |
| uuid-generator | React b23d97fd, as shipped | 68 (67-68) | 96 | 100 | 100 | 3,061 (3,038-3,078) | 7,272 (7,248-7,332) | 63 (53-98) | 0.000 | 4,720 (4,680-4,803) | 3,018 (3,005-3,116) |
| uuid-generator | Dioxus e1eeb95a, as shipped | 74 (63-75) | 96 | 100 | 100 | 3,118 (3,087-5,857) | 5,020 (4,994-6,159) | 0 | 0.000 | 3,907 (3,885-6,074) | 2,774 (2,601-3,016) |
| uuid-generator | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 78 (77-78) | 96 | 100 | 100 | 3,085 (3,083-3,114) | 4,519 (4,516-4,550) | 0 | 0.000 | 3,536 (3,514-3,543) | 2,960 (2,454-3,339) |
| json-diff-checker | React b23d97fd, as shipped | 65 (65-67) | 96 | 100 | 100 | 3,066 (3,017-3,246) | 6,301 (6,218-6,452) | 192 (173-231) | 0.000 | 4,631 (4,584-4,895) | 2,960 (2,955-3,155) |
| json-diff-checker | Dioxus e1eeb95a, as shipped | 73 (73-74) | 96 | 100 | 100 | 3,101 (3,083-3,112) | 5,075 (4,997-5,080) | 81 (77-96) | 0.000 | 4,402 (4,201-4,418) | 3,071 (2,766-3,197) |
| json-diff-checker | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 77 (76-77) | 96 | 100 | 100 | 3,108 (3,086-3,161) | 4,553 (4,451-4,605) | 72 (66-97) | 0.000 | 3,761 (3,725-3,821) | 3,032 (2,385-3,035) |
| number-base-converter | React b23d97fd, as shipped | 70 (70-71) | 100 | 100 | 100 | 3,054 (3,031-3,092) | 5,786 (5,771-6,070) | 45 (35-69) | 0.000 | 4,571 (4,563-4,573) | 3,037 (3,037-3,045) |
| number-base-converter | Dioxus e1eeb95a, as shipped | 82 | 100 | 100 | 100 | 3,426 (3,415-3,431) | 3,730 (3,718-3,743) | 0 | 0.000 | 3,283 (3,102-3,297) | 2,983 (2,626-3,071) |
| number-base-converter | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 83 (82-83) | 100 | 100 | 100 | 3,397 (3,369-3,400) | 3,696 (3,693-3,715) | 0 | 0.000 | 3,028 (3,023-3,045) | 3,195 (3,000-3,349) |

### Lighthouse, desktop

| Page | Build | Performance | Accessibility | Best practices | SEO | FCP ms | LCP ms | TBT ms | CLS | Speed Index ms | CPU index |
| --- | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: |
| home | React b23d97fd, as shipped | 92 (86-94) | 100 | 100 | 100 | 800 (787-1,275) | 1,716 (1,416-1,905) | 0 | 0.000 | 1,289 (1,283-1,783) | 3,013 (2,996-3,039) |
| home | Dioxus e1eeb95a, as shipped | 88 (57-88) | 100 | 100 | 100 | 853 (844-5,087) | 2,043 (2,040-5,417) | 0 | 0.000 | 1,583 (1,571-5,292) | 2,912 (2,082-2,989) |
| home | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 89 (89-90) | 100 | 100 | 100 | 851 (807-854) | 1,840 (1,812-1,898) | 0 | 0.000 | 1,526 (1,418-1,548) | 3,035 (2,999-3,175) |
| hash-generator | React b23d97fd, as shipped | 93 (93-95) | 96 | 100 | 100 | 757 (754-895) | 1,518 (1,379-1,551) | 0 | 0.000 | 1,317 (1,308-1,462) | 3,014 (3,012-3,026) |
| hash-generator | Dioxus e1eeb95a, as shipped | 96 (55-97) | 96 | 100 | 100 | 684 (666-8,155) | 1,241 (1,159-8,483) | 0 | 0.000 | 1,040 (1,004-8,364) | 2,999 (2,822-3,104) |
| hash-generator | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 98 | 96 | 100 | 100 | 684 (650-686) | 1,105 (1,070-1,120) | 0 | 0.000 | 969 (941-984) | 3,115 (3,006-3,353) |
| escaped-json-stringifier | React b23d97fd, as shipped | 95 (77-95) | 96 | 100 | 100 | 761 (743-1,610) | 1,398 (1,388-2,488) | 0 | 0.000 | 1,278 (1,264-2,148) | 3,026 (2,879-3,123) |
| escaped-json-stringifier | Dioxus e1eeb95a, as shipped | 96 (62-96) | 96 | 100 | 100 | 913 (687-3,597) | 1,246 (1,139-3,597) | 0 | 0.000 | 1,192 (1,118-3,635) | 2,982 (2,933-3,525) |
| escaped-json-stringifier | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 96 (96-97) | 96 | 100 | 100 | 700 (694-739) | 1,233 (1,163-1,274) | 0 | 0.000 | 1,057 (1,035-1,097) | 2,973 (2,693-3,085) |
| image-converter | React b23d97fd, as shipped | 95 (65-97) | 100 | 100 | 100 | 788 (759-2,760) | 1,396 (1,074-3,361) | 0 | 0.000 | 1,209 (1,174-3,190) | 3,021 (2,985-10,893) |
| image-converter | Dioxus e1eeb95a, as shipped | 94 (58-96) | 100 | 100 | 100 | 971 (688-4,230) | 1,501 (1,172-4,562) | 0 | 0.000 | 1,284 (1,234-4,485) | 3,098 (2,892-3,120) |
| image-converter | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 91 (65-96) | 100 | 100 | 100 | 1,230 (787-3,004) | 1,451 (1,304-3,226) | 0 | 0.000 | 1,504 (1,192-3,244) | 3,054 (2,307-3,355) |
| uuid-generator | React b23d97fd, as shipped | 89 (80-91) | 100 | 100 | 100 | 974 (824-1,425) | 1,887 (1,768-2,361) | 0 | 0.000 | 1,554 (1,399-2,005) | 3,083 (2,969-8,208) |
| uuid-generator | Dioxus e1eeb95a, as shipped | 97 (97-98) | 100 | 100 | 100 | 755 (680-864) | 1,080 (980-1,084) | 0 | 0.000 | 1,172 (996-1,176) | 3,033 (2,892-3,105) |
| uuid-generator | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 96 (92-97) | 100 | 100 | 100 | 729 (670-1,114) | 1,293 (1,236-1,445) | 0 | 0.000 | 1,043 (1,007-1,327) | 2,629 (2,341-2,986) |
| json-diff-checker | React b23d97fd, as shipped | 94 | 96 | 100 | 100 | 776 (759-794) | 1,413 (1,402-1,431) | 0 | 0.000 | 1,288 (1,273-1,311) | 3,108 (3,090-7,758) |
| json-diff-checker | Dioxus e1eeb95a, as shipped | 96 (96-97) | 96 | 100 | 100 | 699 (697-724) | 1,289 (1,128-1,299) | 0 | 0.000 | 1,076 (1,060-1,163) | 3,083 (2,957-3,112) |
| json-diff-checker | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 96 (96-97) | 96 | 100 | 100 | 675 (671-731) | 1,270 (1,250-1,309) | 0 | 0.000 | 1,035 (1,012-1,067) | 3,003 (2,457-6,451) |
| number-base-converter | React b23d97fd, as shipped | 95 (89-95) | 100 | 100 | 100 | 759 (744-947) | 1,369 (1,345-1,866) | 0 | 0.000 | 1,298 (1,292-1,516) | 3,010 (2,971-3,083) |
| number-base-converter | Dioxus e1eeb95a, as shipped | 98 (55-98) | 100 | 100 | 100 | 744 (701-7,817) | 968 (933-8,151) | 0 | 0.000 | 898 (842-8,042) | 3,227 (2,860-7,855) |
| number-base-converter | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 99 (98-99) | 100 | 100 | 100 | 732 (727-746) | 922 (912-935) | 0 | 0.000 | 875 (860-901) | 2,977 (2,911-9,640) |

### Time to usable, ms

| Page | Build | Ready | First result | Ready, repeat load |
| --- | --: | --: | --: | --: |
| home | React b23d97fd, as shipped | 5,944 (5,519-5,957) | 6,137 (5,752-6,209) | 1,278 (1,266-1,292) |
| home | Dioxus e1eeb95a, as shipped | 8,766 (8,743-10,946) | 10,225 (10,210-12,623) | 3,204 (3,164-3,215) |
| home | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 7,957 (7,954-7,991) | 9,388 (9,377-9,449) | 941 (931-985) |
| hash-generator | React b23d97fd, as shipped | 5,787 (5,776-5,792) | 8,063 (8,058-8,081) | 1,237 (1,201-1,239) |
| hash-generator | Dioxus e1eeb95a, as shipped | 4,346 (3,949-4,638) | 4,768 (4,380-5,060) | 1,913 (1,899-1,916) |
| hash-generator | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 4,078 (4,072-4,091) | 4,540 (4,538-4,547) | 863 (815-924) |
| escaped-json-stringifier | React b23d97fd, as shipped | 5,790 (5,771-5,808) | 6,285 (6,241-6,310) | 1,261 (1,250-1,279) |
| escaped-json-stringifier | Dioxus e1eeb95a, as shipped | 6,798 (5,466-6,904) | 7,238 (5,907-7,367) | 2,541 (2,534-2,583) |
| escaped-json-stringifier | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 5,704 (5,669-5,708) | 6,161 (6,103-6,161) | 922 (900-962) |
| image-converter | React b23d97fd, as shipped | 4,682 (4,677-4,683) | 5,014 (4,985-5,028) | 1,186 (1,186-1,230) |
| image-converter | Dioxus e1eeb95a, as shipped | 5,011 (4,495-5,526) | 5,254 (4,751-5,758) | 1,915 (1,911-1,919) |
| image-converter | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 4,641 (4,608-4,642) | 4,865 (4,858-4,868) | 865 (828-887) |
| uuid-generator | React b23d97fd, as shipped | 5,750 (5,749-5,782) | 7,095 (7,092-7,118) | 1,202 (1,194-1,229) |
| uuid-generator | Dioxus e1eeb95a, as shipped | 4,542 (4,098-4,625) | 4,547 (4,105-4,630) | 1,922 (1,908-1,957) |
| uuid-generator | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 4,190 (4,189-4,257) | 4,194 (4,192-4,261) | 865 (830-869) |
| json-diff-checker | React b23d97fd, as shipped | 5,721 (4,986-5,730) | 9,278 (8,388-9,286) | 1,251 (1,240-1,281) |
| json-diff-checker | Dioxus e1eeb95a, as shipped | 6,112 (6,052-6,521) | 6,655 (6,550-7,020) | 2,564 (2,558-2,637) |
| json-diff-checker | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 5,526 (5,505-5,584) | 6,006 (6,001-6,118) | 968 (893-1,003) |
| number-base-converter | React b23d97fd, as shipped | 5,619 (5,587-5,629) | 7,282 (7,254-7,318) | 1,213 (1,175-1,227) |
| number-base-converter | Dioxus e1eeb95a, as shipped | 3,358 (3,337-3,359) | 3,764 (3,740-3,792) | 1,352 (1,348-1,366) |
| number-base-converter | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 3,325 (3,323-3,326) | 3,716 (3,710-3,732) | 812 (802-818) |

### First load, kB compressed / uncompressed (requests)

| Page | Build | HTML | CSS | JS | WASM | Image and other | Own total | Third party |
| --- | --: | --: | --: | --: | --: | --: | --: | --: |
| home | React b23d97fd, as shipped | 1.4 / 5.1 (1) | 12.2 / 69.7 (1) | 392.0 / 1135.0 (82) | 0.0 / 0.0 (0) | 5.2 / 15.1 (1) | 410.8 / 1224.9 (85) | 358.2 / 362.2 (3) |
| home | Dioxus e1eeb95a, as shipped | 1.3 / 4.6 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 860.5 / 2080.3 (8) | 5.2 / 15.1 (1) | 907.5 / 2314.7 (12) | 358.2 / 362.2 (3) |
| home | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.3 / 4.6 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 860.5 / 2080.3 (8) | 5.2 / 15.1 (1) | 907.5 / 2314.7 (12) | 17.6 / 21.6 (2) |
| hash-generator | React b23d97fd, as shipped | 1.5 / 4.8 (1) | 12.2 / 69.7 (1) | 376.5 / 1099.5 (66) | 0.0 / 0.0 (0) | 5.2 / 15.1 (1) | 395.3 / 1189.1 (69) | 656.2 / 660.2 (4) |
| hash-generator | Dioxus e1eeb95a, as shipped | 1.8 / 5.3 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 344.0 / 874.7 (2) | 5.2 / 15.1 (1) | 391.5 / 1109.8 (6) | 656.2 / 660.2 (4) |
| hash-generator | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.3 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 344.0 / 874.7 (2) | 5.2 / 15.1 (1) | 391.5 / 1109.8 (6) | 34.3 / 38.3 (3) |
| escaped-json-stringifier | React b23d97fd, as shipped | 1.4 / 4.7 (1) | 12.2 / 69.7 (1) | 367.3 / 1076.5 (68) | 0.0 / 0.0 (0) | 5.2 / 15.1 (1) | 386.1 / 1166.0 (71) | 656.2 / 660.2 (4) |
| escaped-json-stringifier | Dioxus e1eeb95a, as shipped | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 149.3 / 492.7 (2) | 390.2 / 971.9 (2) | 5.2 / 15.1 (1) | 562.7 / 1595.3 (7) | 656.2 / 660.2 (4) |
| escaped-json-stringifier | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 149.3 / 492.7 (2) | 390.2 / 971.9 (2) | 5.2 / 15.1 (1) | 562.6 / 1595.3 (7) | 34.3 / 38.3 (3) |
| image-converter | React b23d97fd, as shipped | 1.4 / 4.8 (1) | 12.2 / 69.7 (1) | 236.2 / 676.6 (61) | 0.0 / 0.0 (0) | 5.2 / 15.1 (1) | 255.0 / 766.1 (64) | 639.5 / 643.5 (3) |
| image-converter | Dioxus e1eeb95a, as shipped | 1.8 / 5.3 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 455.2 / 1112.5 (2) | 5.2 / 15.1 (1) | 502.7 / 1347.6 (6) | 639.5 / 643.5 (3) |
| image-converter | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.3 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 455.2 / 1112.5 (2) | 5.2 / 15.1 (1) | 502.7 / 1347.6 (6) | 17.6 / 21.6 (2) |
| uuid-generator | React b23d97fd, as shipped | 1.5 / 4.7 (1) | 12.2 / 69.7 (1) | 367.6 / 1078.3 (69) | 14.1 / 29.9 (1) | 5.2 / 15.1 (1) | 400.5 / 1197.7 (73) | 639.5 / 643.5 (3) |
| uuid-generator | Dioxus e1eeb95a, as shipped | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 369.6 / 916.4 (2) | 5.2 / 15.1 (1) | 417.1 / 1151.4 (6) | 639.5 / 643.5 (3) |
| uuid-generator | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 369.6 / 916.4 (2) | 5.2 / 15.1 (1) | 417.0 / 1151.4 (6) | 17.6 / 21.6 (2) |
| json-diff-checker | React b23d97fd, as shipped | 1.5 / 4.9 (1) | 12.2 / 69.7 (1) | 363.2 / 1068.9 (61) | 0.0 / 0.0 (0) | 5.2 / 15.1 (1) | 382.1 / 1158.5 (64) | 639.5 / 643.5 (3) |
| json-diff-checker | Dioxus e1eeb95a, as shipped | 1.8 / 5.4 (1) | 16.3 / 110.5 (1) | 149.3 / 492.7 (2) | 376.5 / 956.2 (2) | 5.2 / 15.1 (1) | 549.1 / 1579.8 (7) | 639.5 / 643.5 (3) |
| json-diff-checker | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.4 (1) | 16.3 / 110.5 (1) | 149.3 / 492.7 (2) | 376.5 / 956.2 (2) | 5.2 / 15.1 (1) | 549.0 / 1579.8 (7) | 17.6 / 21.6 (2) |
| number-base-converter | React b23d97fd, as shipped | 1.4 / 4.7 (1) | 12.2 / 69.7 (1) | 359.9 / 1061.2 (54) | 0.0 / 0.0 (0) | 5.2 / 15.1 (1) | 378.7 / 1150.6 (57) | 639.5 / 643.5 (3) |
| number-base-converter | Dioxus e1eeb95a, as shipped | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 331.9 / 845.3 (2) | 5.2 / 15.1 (1) | 379.4 / 1080.4 (6) | 639.5 / 643.5 (3) |
| number-base-converter | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 331.9 / 845.3 (2) | 5.2 / 15.1 (1) | 379.4 / 1080.4 (6) | 17.6 / 21.6 (2) |

### First load and first result, kB compressed / uncompressed (requests)

| Page | Build | HTML | CSS | JS | WASM | Image and other | Own total | Third party |
| --- | --: | --: | --: | --: | --: | --: | --: | --: |
| home | React b23d97fd, as shipped | 1.4 / 5.1 (1) | 12.2 / 69.7 (1) | 392.0 / 1135.0 (82) | 0.0 / 0.0 (0) | 5.2 / 15.1 (1) | 410.8 / 1224.9 (85) | 358.2 / 362.2 (3) |
| home | Dioxus e1eeb95a, as shipped | 1.3 / 4.6 (1) | 16.3 / 110.5 (1) | 149.3 / 492.7 (2) | 860.5 / 2080.3 (8) | 5.2 / 15.1 (1) | 1032.5 / 2703.1 (13) | 358.2 / 362.2 (3) |
| home | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.3 / 4.6 (1) | 16.3 / 110.5 (1) | 149.3 / 492.7 (2) | 860.5 / 2080.3 (8) | 5.2 / 15.1 (1) | 1032.5 / 2703.1 (13) | 17.6 / 21.6 (2) |
| hash-generator | React b23d97fd, as shipped | 1.5 / 4.8 (1) | 12.2 / 69.7 (1) | 378.6 / 1104.6 (69) | 8.8 / 18.6 (1) | 5.2 / 15.1 (1) | 406.2 / 1212.7 (73) | 656.2 / 660.2 (4) |
| hash-generator | Dioxus e1eeb95a, as shipped | 1.8 / 5.3 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 344.0 / 874.7 (2) | 5.2 / 15.1 (1) | 391.5 / 1109.8 (6) | 656.2 / 660.2 (4) |
| hash-generator | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.3 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 344.0 / 874.7 (2) | 5.2 / 15.1 (1) | 391.5 / 1109.8 (6) | 34.3 / 38.3 (3) |
| escaped-json-stringifier | React b23d97fd, as shipped | 1.4 / 4.7 (1) | 12.2 / 69.7 (1) | 367.3 / 1076.5 (68) | 0.0 / 0.0 (0) | 5.2 / 15.1 (1) | 386.1 / 1166.0 (71) | 656.2 / 660.2 (4) |
| escaped-json-stringifier | Dioxus e1eeb95a, as shipped | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 149.3 / 492.7 (2) | 390.2 / 971.9 (2) | 5.2 / 15.1 (1) | 562.7 / 1595.3 (7) | 656.2 / 660.2 (4) |
| escaped-json-stringifier | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 149.3 / 492.7 (2) | 390.2 / 971.9 (2) | 5.2 / 15.1 (1) | 562.6 / 1595.3 (7) | 34.3 / 38.3 (3) |
| image-converter | React b23d97fd, as shipped | 1.4 / 4.8 (1) | 12.2 / 69.7 (1) | 236.2 / 676.6 (61) | 0.0 / 0.0 (0) | 5.2 / 15.1 (1) | 255.0 / 766.1 (64) | 980.1 / 984.1 (4) |
| image-converter | Dioxus e1eeb95a, as shipped | 1.8 / 5.3 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 455.2 / 1112.5 (2) | 5.2 / 15.1 (1) | 502.7 / 1347.6 (6) | 980.1 / 984.1 (4) |
| image-converter | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.3 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 455.2 / 1112.5 (2) | 5.2 / 15.1 (1) | 502.7 / 1347.6 (6) | 17.6 / 21.6 (2) |
| uuid-generator | React b23d97fd, as shipped | 1.5 / 4.7 (1) | 12.2 / 69.7 (1) | 367.6 / 1078.3 (69) | 14.1 / 29.9 (1) | 5.2 / 15.1 (1) | 400.5 / 1197.7 (73) | 639.5 / 643.5 (3) |
| uuid-generator | Dioxus e1eeb95a, as shipped | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 369.6 / 916.4 (2) | 5.2 / 15.1 (1) | 417.1 / 1151.4 (6) | 639.5 / 643.5 (3) |
| uuid-generator | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 369.6 / 916.4 (2) | 5.2 / 15.1 (1) | 417.0 / 1151.4 (6) | 17.6 / 21.6 (2) |
| json-diff-checker | React b23d97fd, as shipped | 1.5 / 4.9 (1) | 12.2 / 69.7 (1) | 366.8 / 1078.0 (63) | 73.0 / 148.1 (2) | 5.2 / 15.1 (1) | 458.7 / 1315.7 (68) | 639.5 / 643.5 (3) |
| json-diff-checker | Dioxus e1eeb95a, as shipped | 1.8 / 5.4 (1) | 16.3 / 110.5 (1) | 149.3 / 492.7 (2) | 376.5 / 956.2 (2) | 5.2 / 15.1 (1) | 549.1 / 1579.8 (7) | 639.5 / 643.5 (3) |
| json-diff-checker | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.4 (1) | 16.3 / 110.5 (1) | 149.3 / 492.7 (2) | 376.5 / 956.2 (2) | 5.2 / 15.1 (1) | 549.0 / 1579.8 (7) | 17.6 / 21.6 (2) |
| number-base-converter | React b23d97fd, as shipped | 1.4 / 4.7 (1) | 12.2 / 69.7 (1) | 361.3 / 1064.5 (55) | 11.6 / 24.3 (1) | 5.2 / 15.1 (1) | 391.7 / 1178.2 (59) | 639.5 / 643.5 (3) |
| number-base-converter | Dioxus e1eeb95a, as shipped | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 331.9 / 845.3 (2) | 5.2 / 15.1 (1) | 379.4 / 1080.4 (6) | 639.5 / 643.5 (3) |
| number-base-converter | Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable | 1.8 / 5.2 (1) | 16.3 / 110.5 (1) | 24.2 / 104.3 (1) | 331.9 / 845.3 (2) | 5.2 / 15.1 (1) | 379.4 / 1080.4 (6) | 17.6 / 21.6 (2) |

### Build output: React b23d97fd, as shipped

34,803,787 bytes in 424 files, sha256 98292cd4893d6ae7fe1a8c70f8299a6e923b5862ce5deb0f414e32b15f27d161

- .wasm: 23,917,657 bytes in 16 files
- .js: 9,005,649 bytes in 303 files
- .mjs: 1,264,342 bytes in 1 files
- .html: 403,765 bytes in 85 files
- .css: 89,854 bytes in 3 files
- .txt: 61,912 bytes in 6 files
- .png: 36,765 bytes in 4 files
- .ico: 15,086 bytes in 1 files
- none: 3,981 bytes in 1 files
- .svg: 3,190 bytes in 1 files
- .json: 851 bytes in 1 files
- .xml: 735 bytes in 2 files

Failed measurements: none

### Build output: Dioxus e1eeb95a, as shipped

110,270,969 bytes in 229 files, sha256 9f0efd29b424850e03c06df99e1cd4b73b2963d6d479cd3296999d0ee5768190

- .wasm: 63,760,292 bytes in 94 files
- .onnx: 25,888,640 bytes in 1 files
- .js: 17,980,263 bytes in 21 files
- .mjs: 1,264,385 bytes in 1 files
- .txt: 461,924 bytes in 15 files
- .html: 444,950 bytes in 85 files
- .css: 419,097 bytes in 2 files
- .png: 31,162 bytes in 4 files
- .ico: 15,086 bytes in 1 files
- .svg: 3,190 bytes in 1 files
- .xml: 735 bytes in 2 files
- .json: 712 bytes in 1 files
- none: 533 bytes in 1 files

Failed measurements: usable 3/3 image-converter: page.waitForLoadState: Timeout 30000ms exceeded.

### Build output: Dioxus e1eeb95a, no emoji, diagnostic: /assets/* immutable

110,271,071 bytes in 229 files, sha256 550bca64a68d64f34512428abbcd1530f8db8ca7d0dfd35822ab9661d61f2d27

- .wasm: 63,760,292 bytes in 94 files
- .onnx: 25,888,640 bytes in 1 files
- .js: 17,980,263 bytes in 21 files
- .mjs: 1,264,385 bytes in 1 files
- .txt: 461,924 bytes in 15 files
- .html: 444,950 bytes in 85 files
- .css: 419,097 bytes in 2 files
- .png: 31,162 bytes in 4 files
- .ico: 15,086 bytes in 1 files
- .svg: 3,190 bytes in 1 files
- .xml: 735 bytes in 2 files
- .json: 712 bytes in 1 files
- none: 635 bytes in 1 files

Failed measurements: none

