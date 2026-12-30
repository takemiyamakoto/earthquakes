# A test on 2027

**Frozen on 30 December 2026 at 16:31 UTC**, 01:31 on 31 December in Japan, after the project
owner approved it. Never edit the [protocol](protocol-2027.json), the files in `2027/` or the code
they list. The SHA-256 of `2027/lock.json` at the freeze was
`c451c018153973003b877490b256545e7271e3ad3bfdd75aac1ba49348534803`.

**Question.** When the forecast says it is at least 90% sure, is it right at least 90% of the
time, on a year nobody has seen?

| Claim | Would have passed in single years, 1998–2026 | Since 2014 |
| --- | ---: | ---: |
| **R1, primary.** Right at least 90% of the time, lower bound at least 80% | 27 of 29 | 12 of 13 |
| R2. Speaks at least 1.25 times as often as size and time alone | 28 of 29 | 13 of 13 |
| R3. Gains over a law that counts aftershocks | 16 of 29 | 10 of 13 |
| R4. Gains over that law with depth added | 9 of 29 | 5 of 13 |

R4 is expected to fail. It is listed because it is the strongest simple rival. Those rates are not
fully independent, since the design was made with those years in view.

* **It cannot disturb the other 2027 tests.** It reads depths, so it refuses to run before March 2028
  and before the depth test has its result. It touches none of their files.
* **What is frozen.** The model, fitted on sequences that closed before 21 December 2026, and
  digests of the protocol, model, code and data. The [lock](2027/lock.json) lists all 29 files.
* **Outside proof** is the commit that added the lock, pushed before 2027. A local lock alone
  shows only this computer's clock.
* `prospective.py rehearse` runs every step on 2026. The result is in
  [rehearsal-2026.json](results/rehearsal-2026.json).

* **Before the freeze** the 2027 path was also tried on invented data, 2026's earthquakes moved on by
  366 days. It used no 2027 earthquake.

**To run it**, from 1 March 2028 and after the depth test, check out the commit that added the lock. Set up
Python as in [RUN.md](RUN.md), copy `research/soon/2027/old.csv` to `.cache/soon/old.csv`, add the depth
test's `public/data/confirmation-2027.json`, and run `prospective.py run` once.
