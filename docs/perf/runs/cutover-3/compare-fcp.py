"""First paint (mobile FCP) of the second cutover run against the third, page by page and run by run.
usage: python3 compare-fcp.py   (from anywhere; it reads runs/cutover-2 and runs/cutover-3 beside it)"""
import json
import statistics
from pathlib import Path

RUNS = Path(__file__).resolve().parent.parent
FIRST = (RUNS / 'cutover-2', 'react-71b08346', 'dioxus-cbc539c6')
SECOND = (RUNS / 'cutover-3', 'react-cf2911b1', 'dioxus-287c1e8f')


def fcp(folder, build, page, runs='abc'):
    out = []
    for run in runs:
        data = json.loads((folder / f'{build}-{run}.json').read_text())
        out += data['lighthouse'][page]['mobile']['metrics']['fcp']['runs']
    return statistics.median(out)


print('page | third run, Dioxus over React (pooled, then a / b / c) | second run | React ms second -> third | Dioxus ms second -> third')
for page in json.loads((SECOND[0] / f'{SECOND[1]}-a.json').read_text())['usable']:
    over = lambda spec, runs='abc': (fcp(spec[0], spec[2], page, runs) / fcp(spec[0], spec[1], page, runs) - 1) * 100
    per_run = ' / '.join(f'{over(SECOND, run):+.2f}' for run in 'abc')
    print(
        page,
        f'{over(SECOND):+.2f} ({per_run}) | {over(FIRST):+.2f} |',
        f'{fcp(*FIRST[:2], page):.0f} -> {fcp(*SECOND[:2], page):.0f} |',
        f'{fcp(FIRST[0], FIRST[2], page):.0f} -> {fcp(SECOND[0], SECOND[2], page):.0f}',
    )
