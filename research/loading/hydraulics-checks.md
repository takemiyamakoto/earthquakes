# Additional hydraulic checks after inspection

The [initial plan](hydraulics-plan.md) covered the continuous histories,
fixed-property grid and cross-frequency test. After seeing the initial
scores we also checked three ways the comparison could mislead.

* A deep minus shallow difference can cross zero even while both stress
  excesses stay positive. Count declines and positive-to-negative changes
  separately for deep M2. Inspect the expected directions and the widest
  deep rotation obtainable from one common grid choice per era.
* A matched compression may disadvantage the host-only comparator. Let it
  select compression independently on training M2 and repeat the same
  year shifts.
* A conditional mean is not an individual realization. Simulate 9,999
  independent catalogs conditional on the receivers and years under the
  main hydraulic model and its no-tide counterpart. Compare the absolute
  deep M2 angle change with the length of the change in mean unit vectors.
  Treat these as descriptive checks conditional on the selected sample.
