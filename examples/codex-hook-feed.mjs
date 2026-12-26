// Observe notifications in an existing client without changing approval handling.
import {inventory, notification} from "./codex-hook-fields.mjs";

const methods = new Set(["hook/started", "hook/completed"]);

function selected(method, params, threadId) {
  return methods.has(method) && params?.threadId === threadId && params.run?.executionMode === "sync";
}

function writer(pipe) {
  let active = true;
  function close() {
    if (active) pipe.end();
    active = false;
  }
  function send(value) {
    const line = JSON.stringify(value) + "\n";
    if (Buffer.byteLength(line) > 256 * 1024 || !pipe.write(line)) {
      pipe.end("{}\n");
      active = false;
    }
  }
  pipe.on("error", () => { active = false; });
  return {send, close, active: () => active};
}

export function hookFeed(pipe, row, threadId) {
  if (!threadId || typeof threadId !== "string") throw new Error("Select one thread.");
  const sink = writer(pipe);
  sink.send(inventory(row));
  function observe({method, params}) {
    if (!sink.active() || !selected(method, params, threadId)) return;
    sink.send(notification(method, params));
  }
  return {observe, close:sink.close};
}
