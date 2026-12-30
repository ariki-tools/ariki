# Local test capacity prototype

The [CLI](../commands/run.rs) runs `ariki run --resource tests -- cargo test`
on macOS and Linux. The command is opt-in. A project cannot enable it
or choose its limits. The [guard](../guard/queued.rs) checks the literal
wrapped program as well as the outer command. It does not evaluate shell
expansions or provide process isolation.

Exercise the [queue](mod.rs) and [failure cases](queue_test.rs) with
`cargo test --lib resources:: -- --test-threads=1`. Run the [contention test](../../tests/resource_fifo.rs)
and [runner fixtures](../../tests/resource_runner.rs) with
`cargo test --test resource_fifo --test resource_runner -- --test-threads=1`.

The FIFO fixture starts 50 independent clients together and staggers repeat
polls by client, independently of queue position. A storage error still fails
the test. Check admission order, peak occupancy with one and two slots, and
an empty queue after all releases.

Use one dedicated local SQLite file per user across checkouts. Choose a
trusted local state root independently of repository input. Use the
[private store](storage.rs) for initialization and normal opens.
Supply a trusted boot identifier, a sleep-inclusive monotonic clock in
milliseconds and a consistent user slot limit. A change of boot identifier
means no process from the previous boot can still be alive. Fail closed if
identity is uncertain. Snapshot callbacks run under the writer lock and must
be fast. Never launch a process or sample CPU there.

Enqueue commit order defines FIFO. Polling updates the heartbeat without
extending the deadline. Only the head can reserve. A reservation covers
startup and execution, including surviving workers. Dropping a connection
or losing the reservation handle leaves the slot occupied. A storage error
never grants launch permission. Cancel only waiting tickets. Release only
after failed startup or proof that the supervised job has ended.

The race records admissions and occupancy inside SQLite transactions. Threads
use separate connections and synthetic time. Wall time only bounds the test
and spaces retries. The test covers admission order, not OS scheduling order.
The [runner](runner.rs) takes a policy reader and a typed observer. It owns
signal dispositions and child reaping for this single-purpose process.
[Waiting](waiting.rs) uses an independent 15-second lease and interruptible
backoff. The [admission cycle](cycle.rs) samples for 100 ms when requested,
rejects intervals older than one second and skips sampling at a zero threshold.
Only a blocked head [checks for orphaned reservations](schedule.rs), at most
once per second. [Schedule tests](schedule_test.rs) cover duplicate warnings
and read failures.

A waiting ticket expires at the earlier of its absolute deadline and the end
of its heartbeat lease. Choose a lease long enough for lock contention and
retry delays. Neither timer applies to a reservation. After an ambiguous
commit, polling the same ticket can return `AlreadyReserved`. This allows
reconciliation only. Only a new committed reservation authorizes launch.
Retry a busy release with the same handle. The subprocess fixture exits with
the writer lock held or after a committed reservation and reopens the file.

## Nested requests

[Enqueue](enqueue.rs) checks the calling process group on macOS and Linux
in the same transaction that inserts the ticket. A matching reservation
on this boot and in this PID namespace returns `{"status":"group_conflict"}`.
Stop there. Waiting could deadlock the parent job. A stale group number
can also conflict, so this result never authorizes release or execution.
Use explicit recovery to inspect stranded capacity. Workers that change
groups are outside this check.

[Diagnostics](enqueue_test.rs) omit storage details. [Supervisor tests](supervisor_test.rs)
exercise the leader and a worker remaining in its group after the leader exits.

## Personal limits and queue feedback

The [account adapter](personal.rs) requires HOME to match the effective
account. Use a local home outside Git checkouts. The [initializer](personal/initialize.rs) publishes a complete
`~/.ariki-resources` directory with mode 0700 in a single exclusive rename. Later callers open the existing database.
If initialization is incomplete or the database is missing, check for active
jobs before recovery. Never remove the directory to reset capacity.

The [reader](personal/config.rs) uses the defaults below when
`~/.config/ariki/resources.toml` is absent. To customize them, set all three
fields in that file. The [policy](policy.rs) rejects unknown fields and
invalid values. The reader rejects files larger than 16 KiB, links and
files writable by the group or others. Run the [account tests](personal_test.rs)
with `cargo test --lib resources::personal -- --test-threads=1` and the
[validation tests](policy_test.rs) with `cargo test --lib resources::policy`.

```toml
[resources.tests]
max_concurrent = 2
min_idle_percent = 35
max_wait_seconds = 780
```

Use positive whole numbers for slots and seconds. The idle threshold accepts
whole percentages from 0 to 100. The queue represents slots and milliseconds
as nonzero 32-bit integers. This limits whole seconds to 4,294,967. These
are representation limits, not recommended settings. Keep the heartbeat
lease internal and independent of the user's wait budget. Capture that budget
once at enqueue. Refresh capacity at admission. Lowering it preserves active
jobs, even if the active count temporarily exceeds the new limit. The
[admission check](admission.rs) applies the current idle threshold to
a fresh interval. Sampling happens outside the transaction.

[Wait](status.rs) reports a one-based position among waiting tickets, total
waiting tickets including this one, occupied slots, current limit and time
left until the original deadline. Read these together from one transaction.
Remaining time is a budget, never a start-time estimate. A ticket can lose
its place sooner if it stops renewing. No owner token, command, argument,
working directory or other project name belongs in a diagnostic.

## Proposed CLI and documentation contract

The proposed command is `ariki run --resource tests -- cargo test`. Keep it
out of published command lists until supervision is available.

Use short terminal messages. Leave the child's standard streams intact.
In an interactive foreground terminal explain Ctrl-C once. Surface only
meaningful updates. Never print countdown lines in background logs.

| Situation | Terminal example | Internal typed observation shown as compact JSON |
| --- | --- | --- |
| Another ticket is ahead | Tests queued · #2 | `{"status":"queued","pos":2}` |
| Limit reduced below occupancy | Tests · 3 used · limit 2 | `{"status":"capacity","used":3,"limit":2}` |
| CPU busy | Tests waiting · CPU idle 21% < 35% | `{"status":"cpu","idle":21,"min":35}` |
| Stale readings | Tests waiting · resampling CPU | `{"status":"refresh"}` |
| Sensor unavailable | Test slot reserved · CPU unavailable | `{"status":"reserved_degraded"}` |

A missing ticket alone cannot prove a timeout. For `gone` or `reconcile`,
check the job before any retry. Only a confirmed timeout can justify
“Wait limit reached · tests did not start.”

### Agent feedback

[Feedback](feedback.rs) is an internal prototype. These examples do not
define public flags, framing or a transport. Consume the typed observation
directly. Never infer state from the terminal message or a child's output.
Keep event delivery separate from child streams. The scheduler handles
retries of measurements and lease renewals locally. No model call is
required to poll the queue. Never automatically retry the child.

Use one feedback instance per attempt. By default, emit no progress while
waiting. A caller requesting progress gets the first wait reason once, even
when CPU readings fluctuate or queue positions change. This is an initial
snapshot. The first admission outcome always gets through. A reservation
only accounts for a slot. It does not prove that a process started.

The supervisor must call [finish](completion.rs) with a verified job
outcome or a classified failure. It consumes the feedback instance and
returns the final observation independently of progress suppression.
A child exit of 143 gives `{"status":"exited","code":143}`. Signal 15 gives
`{"status":"signaled","signal":15}`. A queue failure gives
`{"status":"supervisor_error","reason":"queue"}` without raw error text.
The CLI keeps these events out of the child output stream.

The [feedback tests](feedback_test.rs) simulate 10,000 updates. A fresh
reservation produces 21 JSON bytes. An optional initial position of four
adds 27 bytes. These measurements exclude completion, transport framing,
child output and model tokenization.

When the command ships, verify help against the English and Spanish command
references, configuration pages, troubleshooting pages, both READMEs and
both assistant guides. Demonstrate two terminals sharing one slot. Show
how to cancel the second wait, pipe stdout and recognize a test failure.
Document what stays local and the limits of background supervision.

## Clocks and CPU readings

[Clock](clock.rs) reads a boot UUID once per process and continuous milliseconds
on each poll. [Linux](linux.rs) uses the kernel boot ID and CLOCK_BOOTTIME.
[macOS](macos.rs) uses kern.bootsessionuuid and mach_continuous_time.
A missing identity or failed clock read stops admission. Never substitute
wall time or a generated identity. Only share a database within one host
boot and clock namespace. A container with different boot or clock semantics
must not share the host queue.

Collect two [readings](cpu.rs) outside the writer transaction. Use the
[CPU counters](ticks.rs) for the whole machine. Linux counts idle separately
from I/O wait and ignores the guest fields already included in other counters.
macOS totals per-processor records and releases the Mach allocation on each
read. A threshold of 35 requires at least 35 percent idle over the interval.

- Refresh after stale, future, cross-boot or out-of-order measurements, or
  when counters stop advancing or go backwards. The age limit covers the
  entire interval, including time asleep and time waiting for the lock.
- Report unavailable only for a fresh interval with a missing, malformed
  or incomplete counter read. Keep FIFO and the slot limit in force. Use
  the degraded reservation observation above.
- Use the threshold from the same decision as the idle percentage.
  Keep boot identifiers and raw counters out of diagnostics.

[Clock fixtures](clock_test.rs) and [CPU fixtures](cpu_test.rs) separate
synthetic timing and counter cases from native reader checks.

## Two-phase admission

Call [Queue::poll](admission.rs) with no interval for an initial check. A
recent shared interval is also acceptable. The callback supplies current
limits and a fresh clock under the database lock. Propagate clock or policy
errors. Only the oldest live waiter with capacity can receive `Measure`
or `Refresh`. Both request a sample. Only the latter reports an unusable
interval.

Once the transaction returns, collect the interval outside SQLite and poll
again. The second transaction checks the owner, lease, deadline, head, slot
count, current policy and sample age. A late answer cannot restore a lost
ticket. `Busy` leaves the ticket at the head. Wait with bounded backoff
between polls and leave enough time to renew. A sampling request never
reserves capacity.

A new `Queue(Reserved)` or `Degraded` result carries one committed slot.
Both require the same supervision and cleanup. `Degraded` additionally
requires the CPU availability warning. Never launch on `AlreadyReserved`.
The direct reservation helper exists only for tests of SQLite contention.

The caller must space the two reads far enough apart to observe multiple
ticks. A single tick could otherwise look like 100% idle. The maximum sample
age must cover this gap plus lock contention. Renew the waiting lease before
it expires, including during backoff. Choose and test these intervals before
enabling the command. If cancellation loses a race with admission, the owner
must reconcile the reservation and release it after confirming no job lives.

## Private storage prototype

The [store](storage.rs) currently runs only in disposable fixtures. No
production directory or installation flow has been selected. Give it an
existing absolute state directory and the current checkout. The checkout
is an exclusion check and never selects a database. Two checkouts using
the same state directory share capacity.

[Path checks](private.rs) walk from the filesystem root. [POSIX checks](permissions.rs)
require a user-owned directory with mode 0700 and regular, single-link files
with mode 0600. This includes SQLite journal, WAL and shared-memory files.
Parents must be owned by root or the effective user. Only a root-owned
sticky ancestor can be writable by others. The private directory itself
never gets that exception. Do not grant additional access through ACLs.

- Initialize once, explicitly. Build and close a temporary database before
  publishing it without replacing an existing path. An orphaned sidecar
  blocks initialization. If the final directory sync fails, inspect the
  published state before attempting recovery.
- Open without SQLite create or URI flags. [Database checks](database.rs)
  verify the application ID, schema version and table and index definitions
  in one read transaction. The SQLite timeout bounds a lock wait, not total
  filesystem latency. On macOS the store requests full disk synchronization.
  Never create an empty pool as a fallback. Retain existing files for review.
- Treat storage failures as queue failures before launch. Keep paths and
  raw OS and SQLite errors out of model feedback.

| Internal code | Caller response |
| --- | --- |
| `busy` | Retry within the remaining wait and lease budgets. |
| `occupied` | First-use publication stopped. Verify the existing store. |
| `sync_unconfirmed` | Publication succeeded but durability is uncertain. Inspect before retrying. |
| `missing` | Check state continuity before considering initialization. |
| `unsafe` | Inspect ownership, permissions and links. |
| `invalid` | Inspect the database format and schema. |
| `unavailable` | Check local storage and access. |

The caller must ensure stable local paths outside **all** repositories
and a single boot namespace. These checks cover the supplied checkout
and POSIX modes. They cannot isolate another process running as the same
user, detect all ACL grants or prove that a filesystem is local. Do not
replace or move the database or its ancestors while a job is active.

Run the [storage cases](storage_test.rs) and [owner fixtures](permissions_test.rs)
with `cargo test --lib resources::storage -- --test-threads=1`.

## Process supervision

[Job](supervisor.rs) launches a [gated child](child.rs) in its own group.
The [process adapter](managed.rs) keeps the test helper separate from production.
[Program](program.rs) builds the literal argument vector and PATH candidates
before fork. The child inherits the environment, working directory and streams.
A dedicated pipe grants execution. Another reports exec failure.
The [fixtures](supervisor_test.rs) also exercise a synthetic helper.
The CLI never falls back to a shell for a file without an interpreter.

1. Keep the slot while starting the helper. It must exit on EOF without
   running any payload or spawning a worker.
2. [Inspect the group leader](process.rs) using the Linux proc record or
   [macOS process information](macos.rs). [Bind](binding.rs) its PID and
   start time to the reserved ticket, boot and owner in one transaction.
   Only a successful commit allows the one-byte grant. The revised schema
   is for disposable stores only. Older fixture schemas are incompatible.
3. [Poll the session](session.rs) locally. Keep the original child handle
   and reap the leader. An occupied group keeps the slot even if its leader
   has exited. Only a group existence check reporting absence permits
   identity-matched cleanup. Permission errors and inconclusive results
   keep the slot. A reused group number can delay cleanup.
4. Continue polling through startup failures. Retry storage cleanup without
   starting the payload again. Return the original exit status only after
   cleanup succeeds. Repeated terminal polls return the same result.

| Observation | Supervisor action |
| --- | --- |
| Running or stopping | Wait locally. |
| Draining | Keep the slot until the process group is empty. |
| Uncertain | Keep the slot and report uncertainty. |
| Ownership mismatch | Stop automatic cleanup and inspect the job. |
| Not started | Report the launch failure after cleanup. |
| Finished | Deliver the original child status once. |

The [identity tests](process_test.rs) cover unusual process names and
inconclusive group checks. Run Linux fixtures with an init process that
reaps orphans. Zombies may keep a group visible. A supervisor crash leaves
a bound slot occupied pending recovery. Detached descendants are unsupported.
Never infer job completion from a background handle.

[Signals](signals.rs) cancel a pending ticket or reach the supervised group
while its unreaped leader pins the group ID. After reaping, a late signal
ends the wrapper without signaling a potentially reused group. Recovery
retains the slot until the group disappears. The wrapper reports surviving
workers once and reclaims its terminal as soon as the leader exits.
[Terminal control](terminal.rs) transfers foreground ownership only when the
wrapper owns the controlling terminal, neither stdin nor stdout is a pipe
and the parent does not share the foreground group. This keeps a producer,
pager or build tool in the foreground. In these shared cases, if the leader stops on
terminal I/O, terminate the pinned job group and reap it. Ctrl-Z received
by the wrapper first targets the leader. [Delivery](delivery.rs) pauses the
group only after observing that leader stopped. If it already exited,
workers can finish and the wrapper retains the request while draining.
A running leader may handle cancellation itself. Once the supervisor
observes it running without an outstanding stop, the request is consumed.
If the leader later dies from the last forwarded signal, preserve that
cancellation for draining. A clean exit never replays a handled signal.
Once the leader exits, only the wrapper pauses during the wait for workers.
The kernel can discard Ctrl-Z in an orphaned group. Never send signals to the parent's group.
The supervisor caches the terminal state before attempting cleanup, so a
retry never consumes the launch handshake twice. On a stopped child the wrapper
reclaims the terminal, stops itself and resumes the child on continuation.
The runner preserves child status, including signals. Diagnostics distinguish
wrapper errors (125), execution failures (126) and missing executables (127).
A child may also return those codes. Use the typed outcome for attribution.

[Cleanup](cleanup.rs) keeps the original queue connection until a terminal
result is confirmed. After a lost acknowledgement it accepts an absent row
only if the same operation previously matched a deletion. A missing row
without that evidence or a row with a changed identity is ambiguous. A
failed commit can be retried without probing a reused group or relaunching.
If cleanup fails repeatedly, report uncertainty and preserve the known exit status.

## Recovering capacity after a supervisor exits

[Recovery](recovery.rs) is an internal operation for a stalled queue. It
does not start a job, bypass FIFO, infer a child exit status or send a
signal. It requires the same trusted local store, boot and process namespace.
The process that enqueues a request must supervise it. [Owner checks](owner.rs)
record its PID and start time before enqueue and verify the Linux PID
namespace. A different supervisor cannot bind a helper to that ticket.

Read reserved rows and close the read statement before probing processes.
An unbound reservation cannot have granted execution. For a bound job,
require evidence that the supervisor and leader are absent and the group
is empty. Only explicit absence counts. Missing records, a different start
time for the same PID, a changed boot or namespace, and permission errors
keep the slot. Never infer death from a heartbeat.

[Conditional deletion](candidate.rs) compares the entire observed identity,
including null leader fields, in a fresh write transaction. A concurrent
binding, new owner or other recovery makes that observation obsolete.
The result contains counts only. It is not a second launch authorization.

| Count | Meaning |
| --- | --- |
| `released` | Confirmed removal in this transaction |
| `active` | A supervisor, leader or process group is still present |
| `uncertain` | Insufficient evidence to reclaim safely |
| `changed` | The reservation changed or disappeared before deletion |

[Owner fixtures](owner_test.rs), [recovery races](recovery_test.rs) and
[supervisor fixtures](supervisor_test.rs) cover conflicting identities,
concurrent recovery and workers surviving an abrupt supervisor exit.
