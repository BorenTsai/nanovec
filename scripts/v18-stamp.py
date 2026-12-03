# Prefix each stdin line with the wall-clock epoch seconds at which it arrived.
import sys, time
for line in sys.stdin:
    print(f"{time.time():.6f} {line}", end="", flush=True)
