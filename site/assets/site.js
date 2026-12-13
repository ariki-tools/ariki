{
  const flash = (b, text, label) => {
    b.textContent = text;
    setTimeout(() => { b.textContent = label; }, 1600);
  };
  const copy = async (b) => {
    const label = b.textContent;
    const text = document.getElementById(b.dataset.copy).textContent;
    const ok = await navigator.clipboard.writeText(text).then(() => true, () => false);
    flash(b, ok ? b.dataset.done || "Copied" : b.dataset.fail || "Select and copy", label);
  };
  const label = (heads) => (row) => [...row.cells].forEach((c, i) => { c.dataset.l = heads[i] || ""; });
  const stack = (t) => [...t.rows].slice(1).forEach(label([...t.rows[0].cells].map((c) => c.textContent)));
  document.querySelectorAll("button[data-copy]").forEach((b) => b.addEventListener("click", () => copy(b)));
  document.querySelectorAll("table.stack").forEach(stack);
}
