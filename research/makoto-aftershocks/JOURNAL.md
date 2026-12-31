# Journal

30 December 2026, JST.

* 22:56 Plan written and hashed. No aftershock had been counted.
* The first build could not read two of 56,832 Global CMT solutions, whose fixed-width
  centroid fields run together. The field is now read by column.
* First development run, both tiers. In the mechanism tier Makoto scored exactly the same
  as ridge. Its search takes at most 16 inputs, this tier has 19, and the code threw the
  error away. The error now stops the run, and each of three draws leaves out a different
  three inputs. Only this tier was rerun: Makoto went from +0.1065 to +0.1104. The
  first-report tier has 13 inputs and was not affected.
* Choices locked in `results/choice.json` before any parent after 2013 was scored.
* 23:14 Later years scored once with the locked choices. `export`, `check`, `quiet` and
  `memory` were added to the program afterwards. The locked digests are those of the code that made
  the choices. The later code returns the same `scores-first.json`, byte for byte.
* Shuffled inputs gained nothing in six of six worlds. A planted effect of 0.2 per
  standard unit was found at p < 0.05 in three of six worlds, and one of 0.1 in none. A group
  that "adds nothing" here may still have a small effect.
* **Activity was an artefact.** It was the largest group in the planned test (+0.0325). This check was not
  in the plan: repeated on zones without an M4.8+ in the year before, it is worth +0.0005.
  The counts included older sequences still running. Crust thickness did not survive that
  check either. The record of earlier sequences did (+0.0158).
* **Memory, first try.** Also not in the plan. Pairs of earthquakes 2,500 to 5,000 km apart still shared +0.10 of
  the unexplained variation, so the first version could not tell a memory from an overall
  offset. The second takes out each block's overall error and adds pairs up to 20,000 km as a
  control, which come out at zero. Only the second is in `results/memory.json`.
* 23:41 The mechanism tier's group test finished. No mechanism group passed. With mechanisms in, the
  record of earlier sequences no longer clears zero for Makoto's three-fold law, though it does for
  ridge. The README says so beside the finding.
* The planned rule passed two groups, activity and record. Activity is reported as an artefact
  because of the check described above.
