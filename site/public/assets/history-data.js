function rustCommits(chart, csv) {
  // Skip the header and Python prototype. Only Rust commits appear in the plot.
  const lines = csv.trim().split(/\r?\n/).slice(2);
  const sameSize = id => chart.querySelector(id).points.numberOfItems === lines.length;
  const validRow = row => /^[a-f0-9]{40},[0-9-]+,[0-9]+[.][0-9]+,[0-9]+,[01],[01],[0-9]+,[0-9]+,[0-9]+$/.test(row);
  if (!["#scores", "#tests"].every(sameSize) || !lines.every(validRow)) {
    throw new Error("History data does not match the chart");
  }
  return lines.map(line => line.split(","));
}

export async function loadHistory(chart) {
  const response = await fetch(chart.querySelector("[download]").href);
  if (!response.ok) throw new Error("Cannot load history");
  return rustCommits(chart, await response.text());
}
