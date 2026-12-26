const fields = ["eventName", "source", "sourcePath", "handlerType", "displayOrder"];

function select(record, names) {
  const result = {};
  for (const name of names) {
    const value = record[name];
    if (["string", "number", "boolean"].includes(typeof value)) result[name] = value;
  }
  return result;
}

function isExit(text) {
  return typeof text === "string" && /^hook exited with code [1-9][0-9]{0,2}$/.test(text);
}

function reportedError(run) {
  if (run.status !== "failed" || !Array.isArray(run.entries)) return [];
  const errors = run.entries.filter(entry => entry?.kind === "error");
  if (errors.length !== 1) return [];
  const text = errors[0].text;
  if (!isExit(text)) return [];
  return [{kind: "error", text}];
}

function checkInventory(row) {
  const valid = isEmpty(row.errors) && isEmpty(row.warnings);
  if (!valid || typeof row.cwd !== "string") {
    throw new Error("Refresh the Codex inventory before starting capture.");
  }
}

function isEmpty(list) {
  return Array.isArray(list) && list.length === 0;
}

export function inventory(row) {
  checkInventory(row);
  const names = [...fields, "key", "enabled", "trustStatus"];
  return {cwd: row.cwd, hooks: row.hooks.map(h => select(h, names)), errors: [], warnings: []};
}

export function notification(method, params) {
  const names = [...fields, "id", "scope", "executionMode", "startedAt", "durationMs", "status"];
  const run = select(params.run, names);
  run.entries = reportedError(params.run);
  return {method, params: {...select(params, ["threadId", "turnId"]), run}};
}
