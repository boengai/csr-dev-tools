"""Every 30 s: the rate of CLOCK_MONOTONIC against CLOCK_MONOTONIC_RAW, and how far the wall clock stepped or slewed."""
import sys, time
g = time.clock_gettime
def read(): return g(time.CLOCK_MONOTONIC), g(time.CLOCK_MONOTONIC_RAW), g(time.CLOCK_REALTIME)
p = read()
while True:
    time.sleep(30); n = read()
    m, r, w = (b - a for a, b in zip(p, n)); p = n
    with open(sys.argv[1], 'a') as f: f.write(f"{time.strftime('%T')} rate={m / r:.5f} wall_minus_monotonic_ms={(w - m) * 1000:+.1f}\n")
