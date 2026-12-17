#!/usr/bin/env bash
cd /home/boengai/.t3/worktrees/csr-dev-tools/t3-ff3fa64a-30eed6d629416529
S=$1; shift
export LD_LIBRARY_PATH=/tmp/claude-1000/debs/root/usr/lib/x86_64-linux-gnu:/tmp/claude-1000/debs/root/lib/x86_64-linux-gnu
declare -A L
L[defaults]=none
L[reordered_defaults]='["regex-tester","jwt-decoder","unix-timestamp","base64-codec","uuid-generator","json-formatter"]'
L[five_defaults_one_other]='["json-formatter","uuid-generator","base64-codec","jwt-decoder","unix-timestamp","hash-generator"]'
L[three_defaults_three_other]='["json-formatter","uuid-generator","base64-codec","hash-generator","url-parser","css-formatter"]'
L[two_defaults_four_other]='["json-formatter","uuid-generator","hash-generator","url-parser","css-formatter","sql-formatter"]'
L[no_defaults]='["hash-generator","url-parser","css-formatter","sql-formatter","password-generator","word-counter"]'
for build in "$@"; do
  mkdir -p $S/layouts-$build
  for name in defaults reordered_defaults five_defaults_one_other three_defaults_three_other two_defaults_four_other no_defaults; do
    node docs/perf/runs/994/layout-requests.ts $S/dist-$build "${L[$name]}" > $S/layouts-$build/$name.json 2>$S/layouts-$build/$name.err
    echo "$build $name exit=$?"
  done
done
