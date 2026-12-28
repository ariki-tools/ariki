// Client-owned event bus. Never send a request to run, approve or replay a hook.
import processes from "node:child_process";
import {isAbsolute} from "node:path";
import {hookFeed} from "./codex-hook-feed.mjs";

const unavailable = () => new Error("Codex hook observation unavailable.");

async function snapshot(request, cwd) {
  let timer;
  const timeout = new Promise((_, reject) => {
    timer = setTimeout(() => reject(unavailable()), 5000);
  });
  try {
    const {data} = await Promise.race([request("hooks/list", {cwds:[cwd]}), timeout]);
    if (!Array.isArray(data) || data.length !== 1 || data[0].cwd !== cwd) throw unavailable();
    return data[0];
  } catch {
    throw unavailable();
  } finally {
    clearTimeout(timer);
  }
}

function stop(child) {
  if (Number.isSafeInteger(child.pid) && child.pid > 0 && child.exitCode === null && !child.killed) {
    child.kill("SIGKILL");
  }
}

export async function observeHooks({binary, cwd, threadId, request, events}) {
  if (!isAbsolute(binary) || !isAbsolute(cwd) || !threadId || typeof threadId !== "string") {
    throw unavailable();
  }
  let disconnected = false;
  const disconnect = () => { disconnected = true; };
  events.once("close", disconnect);
  const row = await snapshot(request, cwd).finally(() => events.off("close", disconnect));
  if (disconnected) throw unavailable();
  // The embedding client supplies a trusted executable, never a checkout setting.
  let child;
  try {
    child = processes.spawn(binary, ["doctor", "--hooks", "--codex-stream-stdin"], {
      cwd, env:{PATH:"/usr/bin:/bin", HOME:process.env.HOME}, stdio:["pipe", "pipe", "ignore"],
    });
  } catch {
    throw unavailable();
  }
  if (!child.stdin || !child.stdout) {
    // Spawn errors such as EMFILE can arrive after the caller handles rejection.
    child.on("error", () => {});
    stop(child);
    throw unavailable();
  }
  return connect(child, events, row, threadId);
}

function connect(child, events, row, threadId) {
  let feed, ended = false, closing = false, failed = false, report = "", timer;
  function detach() {
    events.off("notification", receive);
    events.off("close", abort);
  }
  function abort() {
    failed = true;
    detach();
    stop(child);
  }
  function receive(message) {
    try {
      feed.observe(message);
      if (!feed.active()) abort();
    } catch {
      abort();
    }
  }
  const result = new Promise(resolve => {
    child.on("error", () => { failed = true; });
    child.stdin.on("error", abort);
    child.stdout.on("error", abort);
    child.stdout.setEncoding("utf8").on("data", chunk => {
      if (failed) return;
      report += chunk;
      if (report.length > 128 * 1024) abort();
    });
    child.once("close", code => {
      ended = true;
      detach();
      clearTimeout(timer);
      const complete = closing && !failed && code === 0 && report.includes("Capture ended:");
      resolve(complete ? {complete, report} : {complete:false});
    });
  });
  function close() {
    if (!closing && !ended && !failed) {
      closing = true;
      detach();
      timer = setTimeout(abort, 5000);
      timer.unref();
      feed.close();
    }
    return result;
  }
  try {
    feed = hookFeed(child.stdin, row, threadId);
    if (!feed.active()) throw unavailable();
    events.on("notification", receive);
    events.once("close", abort);
  } catch {
    abort();
    throw unavailable();
  }
  return {close, result};
}
