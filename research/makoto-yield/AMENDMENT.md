# Amendment 1, before the lock

30 December 2026 JST. Written after the development scores for 2008-13 and before
any score for 2014 or later.

What was seen, in nats per event over one law ([all numbers](results/first-design/develop.json)):

| | prompt | ideal |
| --- | ---: | ---: |
| depth | +0.0114 | +0.0169 |
| ridge | +0.0206 | +0.0259 |
| CART | +0.0141 | +0.0269 |
| Makoto Learn | +0.0174 | +0.0222 |

Ridge led in the main scenario. Makoto and CART add 40 to 80 terms to its eight, and
the plan gave all of them one penalty. The penalty that restrains the splits and folds
also flattens the straight lines.

**Change.** Lines keep the penalty chosen for ridge (10 in both scenarios). Splits and
folds get their own, chosen from 100, 300, 1,000 and 3,000 on the same years. Both
learners look for terms in what that ridge fit leaves. CART and Makoto are treated
alike. Nothing else changes: inputs, searches, candidate, questions and rules stay.

This gives Makoto and CART a second look at 2008-13 that ridge did not need, so
their development scores flatter them. Only 2014 and later can judge.
