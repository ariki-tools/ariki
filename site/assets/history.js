{
  const chart = document.querySelector(".trend");
  const pointAt = (id, index) => chart.querySelector(id).points.getItem(index);
  const moveMarker = (index) => {
    const marker = chart.querySelector("#marker");
    const score = pointAt("#scores", index);
    marker.setAttribute("transform", `translate(${score.x} 0)`);
    marker.querySelector(".quality").setAttribute("cy", score.y);
    marker.querySelector(".suite").setAttribute("cy", pointAt("#tests", index).y);
  };
  const explore = (csv) => {
    // This release snapshot contains only hashes, dates and numeric fields.
    const rows = csv.trim().split("\n").slice(1).map(line => line.split(","));
    const range = chart.querySelector("input");
    const link = chart.querySelector(".revision");
    const spanish = document.documentElement.lang === "es";
    const labels = spanish ? ["pruebas", "Corrección", "Seguridad"] : ["tests", "Fix", "Security"];
    const update = () => {
      const [hash, , score, , fix, security, , , tests] = rows[range.value - 1];
      const kind = Number(fix) + Number(security);
      const value = Number(score).toLocaleString(document.documentElement.lang, {minimumFractionDigits: 4, maximumFractionDigits: 4});
      const note = kind ? " · " + labels[kind] : "";
      chart.querySelector("output").value = `#${range.value} · ${value} · ${tests} ${labels[0]}${note}`;
      link.href = "https://github.com/ariki-tools/ariki/commit/" + hash;
      link.textContent = hash.slice(0, 7);
      moveMarker(range.value - range.min);
    };
    range.addEventListener("input", update);
    update();
    chart.querySelector(".explore").hidden = false;
  };
  fetch(chart.querySelector("[download]").href)
    .then(response => response.ok ? response.text() : Promise.reject(response.status))
    .then(explore)
    .catch(() => { chart.querySelector(".explore").hidden = true; });
}
