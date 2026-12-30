# Changing fault populations in the eleven locations

Exploratory diagnostic on the previously inspected 1986–2025 panel.
We checked matching availability first. Five cells have at least one
three-era match in each depth band under the previous family criteria.
Use the same 212 events, 66 groups, 127 times, cell weights, depth bands
and three eras as in the state and petrology studies. Score both adjacent
changes and last minus first. No fitting or selection using timing scores.

1. Within each cell and depth band evaluate each modeled receiver
   (location, depth and mechanism together) at every event's time and
   the other 126 times in that event's year. Require the diagonal to
   replay the prior tracks. At each time average receivers separately
   for each donor era, then average those three responses equally.
   That fixed mix retains the event times. Also hold each donor era
   fixed by itself. Check attenuation using the RMS over the 127 times.
2. Separate the observed gap algebraically into the fixed mix, the
   change from fixed to own-era mix and the change from own-era mix
   to actual pairings. Compute the three terms separately for each depth.
   Do not call any term causal. Check the split with simultaneous phase
   shifts by UTC year, clustered spatial resampling and omission of
   individual years. Rebuild donor averages when dropping years.
3. Use the earlier recurrence screen for each pair in a three-era
   triplet, in each depth band separately. Require at most 50 km
   horizontally, at most 25 km vertically and signed transported
   mechanism cosine at least 0.7. Count each participating event
   once. Keep cells with both bands, compare against all events on
   those same cells, and normalize the original weights over those
   cells. Check equal weighting of triplets (with reuse), individual
   era pairs and leave-one-cell-out sensitivity. A match is evidence
   of similar catalog geometry only.
