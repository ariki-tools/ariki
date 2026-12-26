import {text} from "node:stream/consumers";
import assert from "node:assert/strict";
import {PassThrough} from "node:stream";
import {hookFeed} from "../examples/codex-hook-feed.mjs";

const pipe = new PassThrough({writableHighWaterMark: 1024});
const path = "/test/hooks.json";
const hook = {sourcePath:path, source:"user", handlerType:"command", eventName:"sessionStart",
  displayOrder:0, key:path+":session_start:0:1", enabled:true, trustStatus:"trusted", command:"PRIVATE"};
const row = {cwd:process.cwd(), hooks:[hook, {...hook,displayOrder:1,key:"x".repeat(100 * 1024)}], errors:[], warnings:[]};
const feed = hookFeed(pipe, row, "example");
feed.observe({method:"item/agentMessage/delta", params:{threadId:"example", delta:"PRIVATE"}});
const run = {...hook, statusMessage:"PRIVATE", executionMode:"sync", scope:"thread", id:"one", startedAt:10, status:"running"};
feed.observe({method:"hook/started", params:{threadId:"other", run}});
feed.observe({method:"hook/started", params:{threadId:"example", run}});
const entries = [{kind:"info", text:"PRIVATE"}, {kind:"error", text:"hook exited with code 5"}];
feed.observe({method:"hook/completed", params:{threadId:"example", run:{...run,entries,status:"failed",durationMs:7}}});
assert.equal(feed.active(), true);
feed.close();
assert.equal(feed.active(), false);
feed.observe({method:"hook/started", params:{threadId:"example", run}});
const output = await text(pipe);
assert.equal(output.trim().split("\n").length,3);
assert.ok(output.length > 100 * 1024);
assert.ok(output.includes("hook exited with code 5"));
assert.ok(!output.includes("PRIVATE"));
assert.throws(() => hookFeed(new PassThrough(), {...row,warnings:["PRIVATE"]}, "example"));
const oversized = new PassThrough();
const large = hookFeed(oversized, {...row, hooks:[{...hook,key:"字".repeat(90000)}]}, "example");
assert.equal(large.active(), false);
assert.equal(await text(oversized), "{}\n");

const slow = new PassThrough();
const slowFeed = hookFeed(slow, row, "example");
for (let i=0; i<8; i++) {
  slowFeed.observe({method:"hook/started", params:{threadId:"example", run:{...run,id:"字".repeat(62000)}}});
}
assert.equal(slowFeed.active(), false);
slowFeed.close();
const buffered = await text(slow);
assert.ok(buffered.endsWith("{}\n"));
assert.ok(Buffer.byteLength(buffered) <= 1024*1024+3);

const broken = new PassThrough();
const observer = hookFeed(broken, row, "example");
broken.emit("error", new Error("closed"));
assert.equal(observer.active(), false);
observer.observe({method:"hook/started", params:{threadId:"example", run}});
broken.end();
assert.equal((await text(broken)).trim().split("\n").length,1);
const closed = new PassThrough();
const disconnected = hookFeed(closed, row, "example");
closed.destroy();
assert.equal(disconnected.active(), false);
process.stdout.write(output);
