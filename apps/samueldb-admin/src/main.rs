//! ADM0 native offline preview only. No actual workflow authority.
#![forbid(unsafe_code)]
mod workflow_runner;
use std::{
    ffi::{OsStr, OsString},
    io::{self, Write},
    process::ExitCode,
};
use workflow_runner::{preview, Effect, WorkflowInput};
fn number(token: &str) -> Option<u64> {
    let b = token.as_bytes();
    if b.is_empty() || b.len() > 20 || (b.len() > 1 && b[0] == b'0') {
        return None;
    }
    b.iter().try_fold(0u64, |n, &d| {
        if d.is_ascii_digit() {
            n.checked_mul(10)?.checked_add(u64::from(d - b'0'))
        } else {
            None
        }
    })
}
fn parse(args: &[&OsStr]) -> Option<WorkflowInput> {
    if args.len() != 10 || args[0].to_str()? != "preview" {
        return None;
    }
    let mut n = [0u64; 8];
    for (out, arg) in n.iter_mut().zip(&args[1..9]) {
        *out = number(arg.to_str()?)?;
    }
    // Numeric grammar admits zero only for observed/expected cursor.
    if [n[0], n[1], n[4], n[5], n[6], n[7]].contains(&0) {
        return None;
    }
    let effect = match args[9].to_str()? {
        "not-submitted" => Effect::NotSubmitted,
        "pending" => Effect::Pending,
        "committed" => Effect::Committed,
        "aborted" => Effect::Aborted,
        "unknown" => Effect::Unknown,
        _ => return None,
    };
    Some(WorkflowInput {
        job: n[0],
        step: n[1],
        expected_cursor: n[2],
        observed_cursor: n[3],
        expected_lease: n[4],
        observed_lease: n[5],
        original_operation: n[6],
        observed_operation: n[7],
        effect,
    })
}
fn deliver(sink: &mut impl Write, mut bytes: &[u8]) -> io::Result<()> {
    while !bytes.is_empty() {
        let n = sink.write(bytes)?;
        if n == 0 || n > bytes.len() {
            return Err(io::ErrorKind::WriteZero.into());
        }
        bytes = &bytes[n..];
    }
    Ok(())
}
fn syntax(sink: &mut impl Write, tag: &[u8]) -> u8 {
    if deliver(sink, tag)
        .and_then(|_| deliver(sink, b"\n"))
        .and_then(|_| sink.flush())
        .is_ok()
    {
        2
    } else {
        7
    }
}
fn run(args: &[&OsStr], out: &mut impl Write, err: &mut impl Write) -> u8 {
    if args.len() != 10 {
        return syntax(err, b"WRONG_ARITY");
    }
    let Some(input) = parse(args) else {
        return syntax(err, b"INVALID_TOKEN");
    };
    let result = preview(input);
    if deliver(out, b"workflow-preview-v1|UNVERIFIED_INPUT|")
        .and_then(|_| deliver(out, result.tag()))
        .and_then(|_| deliver(out, b"\n"))
        .and_then(|_| out.flush())
        .is_ok()
    {
        0
    } else {
        7
    }
}
fn main() -> ExitCode {
    // Host argv admission is external, std allocation is not claimed bounded.
    let mut args = std::env::args_os().skip(1);
    let mut input: [OsString; 10] = core::array::from_fn(|_| OsString::new());
    let mut stderr = io::stderr().lock();
    let mut stdout = io::stdout().lock();
    for item in &mut input {
        let Some(arg) = args.next() else {
            return ExitCode::from(syntax(&mut stderr, b"WRONG_ARITY"));
        };
        *item = arg;
    }
    if args.next().is_some() {
        return ExitCode::from(syntax(&mut stderr, b"WRONG_ARITY"));
    }
    let borrowed = core::array::from_fn::<_, 10, _>(|i| input[i].as_os_str());
    ExitCode::from(run(&borrowed, &mut stdout, &mut stderr))
}
#[cfg(test)]
mod tests {
    use super::*;
    struct BadFlush;
    impl Write for BadFlush {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(io::ErrorKind::Other.into())
        }
    }
    #[test]
    fn exact_preview_and_local_error() {
        let args = [
            "preview",
            "1",
            "4",
            "4",
            "4",
            "8",
            "8",
            "9",
            "9",
            "committed",
        ]
        .map(OsStr::new);
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert_eq!(run(&args, &mut out, &mut err), 0);
        assert_eq!(
            out,
            b"workflow-preview-v1|UNVERIFIED_INPUT|advance-proposal\n"
        );
        let mut bad = args;
        bad[9] = OsStr::new("private-unknown");
        out.clear();
        assert_eq!(run(&bad, &mut out, &mut err), 2);
        assert_eq!(err, b"INVALID_TOKEN\n");
        assert!(out.is_empty());
        assert_eq!(run(&args, &mut BadFlush, &mut err), 7);
        assert_eq!(number("18446744073709551615"), Some(u64::MAX));
        assert_eq!(number("18446744073709551616"), None);
        assert_eq!(number("01"), None);
    }
}
