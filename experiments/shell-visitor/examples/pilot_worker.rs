//! Private pilot worker. It cannot write a hook reply.
#[path = "observe/metrics.rs"]
mod metrics;
#[path = "pilot_worker/sender.rs"]
mod sender;
#[path = "observe/session.rs"]
mod session;

use ariki::{
    adapters::{Agent, parse},
    config::Config,
};
use serde_json::Value;
use session::Session;
use std::{
    io::{self, Read},
    process::ExitCode,
};

const MAX_INPUT: u64 = 16 * 1024;

fn read_event(mut reader: impl Read) -> Option<Value> {
    let mut bytes = Vec::new();
    reader
        .by_ref()
        .take(MAX_INPUT + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > MAX_INPUT as usize {
        // Give the host a bounded chance to finish writing an oversized event.
        let _ = io::copy(&mut reader.take(1024 * 1024), &mut io::sink());
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

fn sample(agent: Agent, input: impl Read) -> Option<u8> {
    let event = parse(agent, &read_event(input)?);
    let mut session = Session::new(agent);
    session.pre_tool(&event, &Config::default(), false);
    encode(&session.totals)
}

// Only fixed result codes cross the worker boundary. Reserve non-protocol
// statuses (including panic and signal exits) for worker failures.
fn encode(t: &metrics::Totals) -> Option<u8> {
    if t.compared != 1 || t.unresolved > 1 || t.shadow_over_20ms > 1 {
        return None;
    }
    let kind = match (
        t.unchanged,
        t.allow_to_ask,
        t.allow_to_deny,
        t.ask_to_deny,
        t.weaker,
    ) {
        (1, 0, 0, 0, 0) => 0,
        (0, 1, 0, 0, 0) => 1,
        (0, 0, 1, 0, 0) => 2,
        (0, 0, 0, 1, 0) => 3,
        (0, 0, 0, 0, 1) => 4,
        _ => return None,
    };
    Some(40 + kind + 5 * t.unresolved as u8 + 10 * t.shadow_over_20ms as u8)
}

#[cfg(target_os = "linux")]
fn prevent_dump() -> bool {
    use std::ffi::{c_int, c_ulong};
    const PR_SET_DUMPABLE: c_int = 4;
    unsafe extern "C" {
        fn prctl(option: c_int, ...) -> c_int;
    }
    // SAFETY: Linux takes four unsigned long values here, no pointers.
    // Decline to read the event if the kernel cannot exclude worker dumps.
    unsafe {
        prctl(
            PR_SET_DUMPABLE,
            0 as c_ulong,
            0 as c_ulong,
            0 as c_ulong,
            0 as c_ulong,
        ) == 0
    }
}

fn main() -> ExitCode {
    std::panic::set_hook(Box::new(|_| {}));
    if std::env::args().nth(1).as_deref() == Some("sample") {
        let _ = sender::sample();
        return ExitCode::SUCCESS;
    }
    #[cfg(target_os = "linux")]
    if !prevent_dump() {
        return ExitCode::from(62);
    }
    let agent = std::env::args().nth(1).and_then(|s| Agent::parse(&s));
    let code = agent
        .and_then(|a| sample(a, io::stdin().lock()))
        .unwrap_or(60);
    ExitCode::from(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_cannot_overlap() {
        let mut totals = metrics::Totals {
            compared: 1,
            unchanged: 1,
            unresolved: 2,
            ..Default::default()
        };
        assert_eq!(encode(&totals), None);
        totals.unresolved = 1;
        totals.shadow_over_20ms = 2;
        assert_eq!(encode(&totals), None);
    }

    #[test]
    fn input_is_bounded_before_decoding() {
        let mut input = vec![b' '; MAX_INPUT as usize];
        input[0] = b'0';
        assert_eq!(read_event(&input[..]), Some(Value::from(0)));
        input.push(b' ');
        assert!(read_event(&input[..]).is_none());
    }

    #[test]
    fn invalid_events_are_unmeasured() {
        for event in ["", "not json", "null", "{}", r#"{"tool_name":"Edit"}"#] {
            assert_eq!(sample(Agent::Codex, event.as_bytes()), None);
        }
    }
}
