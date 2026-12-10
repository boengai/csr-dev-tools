"""Checks that the machine's clock runs true before a timing session, and can log it during one.

Compares CLOCK_MONOTONIC, which Chromium's timings and the harness's throttle run on, with CLOCK_MONOTONIC_RAW, which no
time daemon adjusts. On a good machine the ratio is 1.000. A daemon that slews the clock, or WSL2 stepping it against
Windows and a second time source, moves it, and every millisecond the session reports moves with it (#970).

  python3 check-clock.py                   two minutes, a line every 15 s; exit 1 if any window is off by more than 0.03%
  python3 check-clock.py --log clock.txt   for the whole session, a line every 30 s, appended to the file; stop it with a signal
"""
import argparse
import sys
import time

LIMIT = 0.0003  # the clock was within 0.03% of true until the first bad window of the second run
clock = time.clock_gettime


def read():
    return clock(time.CLOCK_MONOTONIC), clock(time.CLOCK_MONOTONIC_RAW), clock(time.CLOCK_REALTIME)


parser = argparse.ArgumentParser()
parser.add_argument('--seconds', type=int, default=120, help='length of the check')
parser.add_argument('--every', type=int, help='window length in seconds (15; 30 with --log)')
parser.add_argument('--log', help='append one line per window to this file and run until stopped')
args = parser.parse_args()
every = args.every or (30 if args.log else 15)
if args.seconds < 1 or every < 1:
    parser.error('--seconds and --every must be at least 1')

start = previous = read()
worst = 0.0
while args.log is not None or time.monotonic() - start[0] < args.seconds:
    time.sleep(every)
    now = read()
    mono, raw, wall = (b - a for a, b in zip(previous, now))
    previous = now
    rate = mono / raw
    if args.log is None:
        print(f'rate {rate:.5f}   wall minus monotonic {(wall - mono) * 1000:+.1f} ms')
        worst = max(worst, abs(rate - 1))
    else:
        with open(args.log, 'a') as out:
            out.write(f"{time.strftime('%T')} rate={rate:.5f} wall_minus_monotonic_ms={(wall - mono) * 1000:+.1f}\n")
if args.log is None:
    total = (previous[0] - start[0]) / (previous[1] - start[1])
    print(f'whole check {total:.5f}, worst window off by {worst * 100:.3f}%')
    sys.exit(1 if worst > LIMIT else 0)
