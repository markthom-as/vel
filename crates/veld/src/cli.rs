//! Synchronous CLI boundary: no config, logging, storage, runtime or sync access.
use std::{ffi::OsString, io::Write};

const HELP: &str = "Vel daemon\n\nUsage: veld [OPTIONS]\n\nOptions:\n  -h, --help     Print help\n  -V, --version  Print version\n\nWith no arguments, start the daemon using the existing environment/configuration.\n";

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Start,
    Help,
    Version,
}

fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Action, OsString> {
    let mut action = Action::Start;
    for arg in args {
        match arg.to_str() {
            Some("-h" | "--help") => action = Action::Help,
            Some("-V" | "--version") if action != Action::Help => action = Action::Version,
            Some("-V" | "--version") => {}
            _ => return Err(arg),
        }
    }
    Ok(action)
}

/// Validate every argument before invoking startup. Help wins over version;
/// unknown arguments (including positional/non-Unicode values) always fail.
/// Writers and startup are injected so tests cannot start a real daemon.
pub(super) fn dispatch(
    args: impl IntoIterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
    startup: impl FnOnce() -> u8,
) -> u8 {
    let result = match parse(args) {
        Ok(Action::Start) => return startup(),
        Ok(Action::Help) => stdout.write_all(HELP.as_bytes()),
        Ok(Action::Version) => writeln!(stdout, "veld {}", env!("CARGO_PKG_VERSION")),
        Err(arg) => {
            let _ = writeln!(stderr, "error: unrecognized argument {arg:?}\n\nUsage: veld [OPTIONS]\nTry 'veld --help' for more information.");
            return 2;
        }
    };
    if result.is_ok() {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_early(args: &[&str], status: u8, out: &str, err: &str) {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let actual = dispatch(
            args.iter().map(OsString::from),
            &mut stdout,
            &mut stderr,
            || {
                panic!("early CLI path reached daemon startup");
            },
        );
        assert_eq!(actual, status);
        assert_eq!(String::from_utf8(stdout).unwrap(), out);
        assert_eq!(String::from_utf8(stderr).unwrap(), err);
    }

    #[test]
    fn help_aliases_exit_successfully_without_startup() {
        for flag in ["-h", "--help"] {
            check_early(&[flag], 0, HELP, "");
        }
    }

    #[test]
    fn version_aliases_exit_successfully_without_startup() {
        for flag in ["-V", "--version"] {
            check_early(
                &[flag],
                0,
                &format!("veld {}\n", env!("CARGO_PKG_VERSION")),
                "",
            );
        }
    }

    #[test]
    fn invalid_arguments_fail_even_alongside_informational_flags() {
        for bad in ["--unknown", "--config", "start", "--", "-v", "-hV", ""] {
            let error = format!("error: unrecognized argument {bad:?}\n\nUsage: veld [OPTIONS]\nTry 'veld --help' for more information.\n");
            for args in [vec![bad], vec!["--help", bad], vec![bad, "--version"]] {
                check_early(&args, 2, "", &error);
            }
        }
    }

    #[test]
    fn repeated_flags_and_help_version_precedence() {
        for args in [
            vec!["-h", "--help"],
            vec!["--version", "-h"],
            vec!["-h", "-V"],
        ] {
            check_early(&args, 0, HELP, "");
        }
        check_early(
            &["-V", "--version"],
            0,
            &format!("veld {}\n", env!("CARGO_PKG_VERSION")),
            "",
        );
    }

    #[test]
    fn no_arguments_preserve_startup_and_its_status() {
        let mut calls = 0;
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        assert_eq!(
            dispatch([], &mut stdout, &mut stderr, || {
                calls += 1;
                7
            }),
            7
        );
        assert_eq!(calls, 1);
        assert!(stdout.is_empty() && stderr.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn non_unicode_argument_is_rejected_without_startup() {
        use std::os::unix::ffi::OsStringExt;
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let bad = OsString::from_vec(vec![0xff]);
        assert_eq!(
            dispatch([bad], &mut stdout, &mut stderr, || panic!("startup")),
            2
        );
        assert!(stdout.is_empty());
        assert!(String::from_utf8(stderr)
            .unwrap()
            .contains("unrecognized argument"));
    }

    #[test]
    fn output_failure_is_nonzero_and_never_starts_daemon() {
        struct Broken;
        impl Write for Broken {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        for flag in ["--help", "--version"] {
            assert_eq!(
                dispatch(
                    [OsString::from(flag)],
                    &mut Broken,
                    &mut Vec::new(),
                    || panic!("startup")
                ),
                1
            );
        }
    }
}
