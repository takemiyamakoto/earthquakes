// Within a band the two models need not assign exactly the same cells.
function calibration(s) {
  const edges = [
    "0",
    "0.0001",
    "0.001",
    "0.01",
    "0.1",
    "1",
    "5",
    "10",
    "25",
    "50",
    "100",
  ];
  const rateText = (v) =>
    (v >= 0.01 ? (100 * v).toFixed(1) : Number((100 * v).toPrecision(2))) + "%";
  const plot = [];
  const rows = s.forecast.bands.map((b, i) => {
    const comp = s.Soon.bands[i];
    const display = (a, reference) => {
      if (!a.cells) return "—";
      const x = a.expected / a.cells,
        y = a.occupied / a.cells;
      const ax = (v) =>
        Math.max(0, Math.min(1, 1 + Math.log10(Math.max(1e-7, v)) / 7));
      const px = 30 + 280 * ax(x),
        py = 298 - 280 * ax(y);
      const title =
        (reference ? "Soon" : "Deep") +
        ", " +
        rateText(x) +
        " forecast, " +
        rateText(y) +
        " recorded";
      if (y > 0)
        plot.push(
          reference
            ? '<rect x="' +
                (px - 5) +
                '" y="' +
                (py - 5) +
                '" width="10" height="10" fill="none" stroke="#ceafff" stroke-width="2"><title>' +
                title +
                "</title></rect>"
            : '<circle cx="' +
                px +
                '" cy="' +
                py +
                '" r="3.5" fill="#83d8ff"><title>' +
                title +
                "</title></circle>",
        );
      return rateText(x) + " / " + rateText(y);
    };
    return (
      "<tr><td>" +
      edges[i] +
      "–" +
      edges[i + 1] +
      "</td><td>" +
      display(comp, true) +
      "</td><td>" +
      display(b, false) +
      "</td></tr>"
    );
  });
  $("bins").innerHTML = rows.join("");
  $("points").innerHTML = plot.join("");
  const delay = data.delays[$("period").value];
  const use = days === "1" && delay;
  $("sensitivity").hidden = !use;
  if (use) {
    const x = delay.ordinary.deepMinus;
    let line =
      "The added daily gain over ridge came from recent activity (" +
      num(x.ridge.activeContribution, 6) +
      ") and the rest of the grid (" +
      num(x.ridge.outsideContribution, 6) +
      "). ";
    if (x.ridge.stability)
      line +=
        "Resampling six complete two-year windows gives a 95% range of " +
        band(x.ridge.stability.pairedBlockRange, 6) +
        " over ridge. This wider range includes zero. ";
    else
      line +=
        "The 2026 extension has only one partial window. Deep trailed CART in all four longitude sectors. ";
    line +=
      "With delays applied to all three corrections, Deep scored " +
      num(delay.delayed.deepMinus.ridge.gain, 6) +
      " against ridge and " +
      num(delay.delayed.deepMinus.cart.gain, 6) +
      " against CART. These are additional checks after scoring.";
    $("sensitivity").textContent = line;
  }
}
