# W-14 design §6.8: the gift-series ranges. Usage: python3 -I design/w14-tools/giftband.py
import datetime as d, math
tip, t = 973352, 1793000000
D = 52560
b0 = d.datetime(2027,10,26,tzinfo=d.timezone.utc)
H0 = tip + math.ceil((b0.timestamp()-t)/570)
for e in [0,1,2,5,10,17]:
    H = H0 + e*D
    early = d.datetime.fromtimestamp(t+(H-tip)*570, d.timezone.utc).date()
    late = d.datetime.fromtimestamp(t+(H-tip)*630, d.timezone.utc).date()
    b = d.date(2027+e,10,26)
    print(f"e={e:2d} H={H:,} birthday={b} early={early} ({(early-b).days:+d} d) late={late} ({(late-b).days:+d} d)")
