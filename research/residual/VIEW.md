# Reading the offline comparison

Open [the explorer](index.html) in a browser. No server or network is
needed. The horizon and period controls update the score, yearly gains,
calibration and complete model table. Select a reference to change the
annual comparison. Blue and violet show the signs of score differences.
All three references use one horizontal scale. The yearly strip rescales
for each comparison, with zero at its midline. The historical diagnosis,
local grids and learned chain illustrate the original daily question
independently of these filters.

## Reading the grids

The year slider and day selector show [37 daily examples](results/scenes.json).
Each pair covers the same 99 equal-area cells, centered on a chosen
cell with north up. Longitudes wrap and adjacent rows are offset to
reflect the varying number of cells per latitude ring. This schematic
grid uses the cell centers and does not draw a physical rupture or a
coastline. Use either grid to select a cell by click, tap or arrow key.
A green dot means at least one recorded event. Warm colors show the
estimated chance on the same logarithmic scale in both maps. Values
below 0.0001% share one color. The table reports the individual values.

For each year, sort all issues by worldwide change in count score from
Soon, including days with no events. Take the first, middle (upper of
two) and last issue. Center each panel on the largest absolute cell
contribution to that day's score difference. These are post hoc examples.
Even the middle day can feature an unusual cell. The two shortcut
buttons jump to the extremes over the entire period. The learned rule
uses a different criterion chosen before seeing the illustration,
the largest absolute change in expected count from ridge in 2024–25
among recently active cells. Its outcome was excluded from selection.

The [exporter](scenes.py) reconstructs labels from the earlier ComCat
tables and decodes the archived global grid. It recomputes the corrections
for the entire issue and checks the global total against the original
score to 10⁻⁸ nats before exporting a window. The display computes
probabilities from the stored count and preceding block conversion.
Ridge and Deep values are rounded only for presentation.
