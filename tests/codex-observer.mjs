import processes from "node:child_process";
import {mock} from "node:test";
import assert from "node:assert/strict";
import {EventEmitter} from "node:events";
import {resolve} from "node:path";
import {observeHooks} from "../examples/codex-observer.mjs";

const binary = resolve(process.argv[2]);
const cwd = process.cwd();
const events = new EventEmitter();
const threadId = "fixture";
const slot = {source:"user", sourcePath:"/test/hooks.json", handlerType:"command", eventName:"sessionStart"};
const hooks = [0,1,2].map(displayOrder => ({
  ...slot, displayOrder, enabled:true, trustStatus:"trusted",
  key:slot.sourcePath+":session_start:0:"+displayOrder, command:"PRIVATE",
}));
const row = {cwd, hooks, errors:[], warnings:[]};
function request(method, params) {
  assert.equal(method, "hooks/list");
  assert.deepEqual(params, {cwds:[cwd]});
  return {data:[row]};
}
const start = options => observeHooks({binary, cwd, threadId, events, request, ...options});
function send(index, code, thread = threadId) {
  const run = {...slot, displayOrder:index, id:String(index), scope:"thread",
    executionMode:"sync", durationMs:5, status:"running"};
  events.emit("notification", {method:"hook/started", params:{threadId:thread, run}});
  run.status = code ? "failed" : "completed";
  run.entries = [{kind:"info", text:"PRIVATE"}, {kind:"error", text:"hook exited with code "+code}];
  events.emit("notification", {method:"hook/completed", params:{threadId:thread, run}});
}
const observer = await start();
events.emit("notification", {method:"item/agentMessage/delta", params:{threadId,delta:"PRIVATE"}});
send(0, 1, "unrelated");
[0,5,255].forEach((code, i) => send(i,code));
const result = await observer.close();
assert.equal(await observer.close(), result);
assert.equal(result.complete, true);
assert.match(result.report, /reported_exit unknown · candidate 0\/0/);
assert.match(result.report, /reported_exit 5 · candidate 0\/1/);
assert.match(result.report, /reported_exit 255 · candidate 0\/2/);
assert.match(result.report, /3 paired/);
assert.ok(!result.report.includes("PRIVATE"));
assert.equal(events.listenerCount("notification"), 0);

const interrupted = await start();
send(1, 5);
events.emit("close");
assert.deepEqual(await interrupted.result, {complete:false});
assert.deepEqual(await (await start()).close(), {complete:false});
await assert.rejects(start({binary:"ariki"}));
await assert.rejects(start({request:() => ({data:[row,row]})}));
await assert.rejects(start({request:() => ({data:[{...row,cwd:"/wrong"}]})}));
await assert.rejects(start({request:() => {events.emit("close");return {data:[row]};}}));
await assert.rejects(start({request:() => {throw Error("PRIVATE");}}), /^Error: Codex hook observation unavailable\.$/);
assert.deepEqual(events.eventNames(), []);

const malformed = await start();
assert.doesNotThrow(() => events.emit("notification", null));
assert.deepEqual(await malformed.result, {complete:false});
assert.deepEqual(events.eventNames(), []);
await assert.rejects(start({binary:binary+"/unavailable"}), /^Error: Codex hook observation unavailable\.$/);
const throwing = mock.method(processes, "spawn", () => { throw Error("PRIVATE"); });
try {
  await assert.rejects(start(), /^Error: Codex hook observation unavailable\.$/);
} finally {
  throwing.mock.restore();
}
assert.deepEqual(events.eventNames(), []);

// Node can return a child without pipes and emit EMFILE on the next tick.
let signals = 0;
const unavailable = mock.method(processes, "spawn", () => {
  const child = new EventEmitter();
  child.kill = () => { signals++; };
  process.nextTick(() => child.emit("error", new Error("EMFILE")));
  return child;
});
try {
  await assert.rejects(start(), /^Error: Codex hook observation unavailable\.$/);
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(events.eventNames(), []);
} finally {
  unavailable.mock.restore();
  assert.equal(signals, 0);
}
