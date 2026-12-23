//! CLI1 native catalogue front door. Only host-admitted OS argv and static
//! output fragments. No DB, config or effect dispatch.
#![forbid(unsafe_code)]
use samueldb_cli::{parse, CommandShape, ParseError};
use std::{
    ffi::{OsStr, OsString},
    io::{self, Write},
    process::ExitCode,
};
fn deliver(sink: &mut impl Write, mut bytes: &[u8]) -> io::Result<()> {
    while !bytes.is_empty() {
        let count = sink.write(bytes)?;
        if count == 0 || count > bytes.len() {
            return Err(io::ErrorKind::WriteZero.into());
        }
        bytes = &bytes[count..];
    }
    Ok(())
}
fn record(sink: &mut impl Write, shape: CommandShape) -> io::Result<()> {
    for fragment in [
        "catalog-v1|",
        shape.group().name(),
        "|",
        shape.category().name(),
        "|",
    ] {
        deliver(sink, fragment.as_bytes())?;
    }
    for (i, mode) in shape.modes().iter().enumerate() {
        if i != 0 {
            deliver(sink, b",")?;
        }
        deliver(sink, mode.name().as_bytes())?;
    }
    deliver(sink, b"|executable=false\n")?;
    sink.flush()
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
fn run(args: &[&OsStr], stdout: &mut impl Write, stderr: &mut impl Write) -> u8 {
    if args.len() != 2 {
        return syntax(stderr, b"WRONG_ARITY");
    }
    let (Some(group), Some(verb)) = (args[0].to_str(), args[1].to_str()) else {
        return syntax(stderr, b"INVALID_TOKEN");
    };
    match parse(&[group, verb]) {
        Ok(shape) => {
            if record(stdout, shape).is_ok() {
                0
            } else {
                7
            }
        }
        Err(ParseError::WrongArity) => syntax(stderr, b"WRONG_ARITY"),
        Err(ParseError::UnknownGroup) => syntax(stderr, b"UNKNOWN_GROUP"),
        Err(ParseError::UnsupportedVerb) => syntax(stderr, b"UNSUPPORTED_VERB"),
    }
}
fn main() -> ExitCode {
    // Host startup admission is separate; std args_os allocation is not
    // claimed bounded or fallible here. Fixed local slots, no unchecked Vec.
    let mut args = std::env::args_os().skip(1);
    let mut input: [OsString; 2] = core::array::from_fn(|_| OsString::new());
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
    ExitCode::from(run(
        &[input[0].as_os_str(), input[1].as_os_str()],
        &mut stdout,
        &mut stderr,
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Failing {
        writes: u8,
        flush_fail: bool,
    }
    impl Write for Failing {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.writes == 0 {
                return Err(io::ErrorKind::Interrupted.into());
            }
            self.writes -= 1;
            Ok(bytes.len().min(1))
        }
        fn flush(&mut self) -> io::Result<()> {
            if self.flush_fail {
                Err(io::ErrorKind::Other.into())
            } else {
                Ok(())
            }
        }
    }
    #[test]
    fn exact_record_and_delivery() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let a = [OsStr::new("restore"), OsStr::new("describe")];
        assert_eq!(run(&a, &mut out, &mut err), 0);
        assert_eq!(
            out,
            b"catalog-v1|restore|RestoreWorkflow|Inspect,Stage,Promote,Resolve|executable=false\n"
        );
        assert!(err.is_empty());
        out.clear();
        let bad = [OsStr::new("secret"), OsStr::new("describe")];
        assert_eq!(run(&bad, &mut out, &mut err), 2);
        assert_eq!(err, b"UNKNOWN_GROUP\n");
        assert!(out.is_empty());
        let mut fail = Failing {
            writes: 3,
            flush_fail: false,
        };
        assert_eq!(run(&a, &mut fail, &mut err), 7);
        let mut fail = Failing {
            writes: u8::MAX,
            flush_fail: true,
        };
        assert_eq!(run(&a, &mut fail, &mut err), 7);
    }
}
