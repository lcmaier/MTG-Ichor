//! The call logger `card_paths.py` adds to its throwaway copy of the engine.
//! Nothing in the engine itself names it.
//!
//! It writes two kinds of line to the file `CALLS_OUT` names. One when a
//! function is entered: how deep the call is, the function, the line that
//! called it, and each argument that can be printed. And one when it returns
//! something that can be printed: `gave`, the call's number, the value.

use std::cell::RefCell;
use std::fmt::{Debug, Write as _};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::panic::Location;

/// A value longer than this is cut: a whole game prints as megabytes.
const LONGEST_VALUE: usize = 400;

struct Log {
    depth: usize,
    calls: usize,
    /// Set while a value is printed: the functions its `Debug` calls are the
    /// logger's doing, so they are not logged.
    printing: bool,
    out: Option<BufWriter<File>>,
}

thread_local! {
    static LOG: RefCell<Log> = RefCell::new(Log {
        depth: 0,
        calls: 0,
        printing: false,
        out: std::env::var("CALLS_OUT").ok().map(|path| BufWriter::new(File::create(path).expect("the call log"))),
    });
}

/// A call being run, with its number; none for a call that is not logged.
pub struct Call(Option<usize>);

pub fn enter(function: &'static str, from: &'static Location<'static>, given: &[(&str, Option<String>)]) -> Call {
    let entered = LOG.try_with(|log| {
        let mut log = log.borrow_mut();
        if log.printing {
            return None;
        }
        let (depth, number) = (log.depth, log.calls);
        log.depth += 1;
        log.calls += 1;
        if let Some(out) = log.out.as_mut() {
            write!(out, "{depth}\t{function}\t{}:{}", from.file(), from.line()).expect("the call log");
            for (name, value) in given {
                if let Some(value) = value {
                    write!(out, "\t{name}={value}").expect("the call log");
                }
            }
            writeln!(out).expect("the call log");
        }
        Some(number)
    });
    Call(entered.unwrap_or(None))
}

impl Call {
    pub fn gave(&self, value: Option<String>) {
        let (Some(number), Some(value)) = (self.0, value) else { return };
        let _ = LOG.try_with(|log| {
            if let Some(out) = log.borrow_mut().out.as_mut() {
                writeln!(out, "gave\t{number}\t{value}").expect("the call log");
            }
        });
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        if self.0.is_some() {
            let _ = LOG.try_with(|log| log.borrow_mut().depth -= 1);
        }
    }
}

/// Runs a function's body, so that its `return`s and `?`s come back here and
/// the value can be logged on its way out.
pub fn run<R>(body: impl FnOnce() -> R) -> R {
    body()
}

/// A value's text: `shown!(x)` is `Some` where `x`'s type can be printed and
/// `None` where it can't. `Prints` is found first, and `DoesNotPrint` only
/// where the type has no `Debug`, since it takes one more `&` to reach.
#[macro_export]
macro_rules! shown {
    ($value:expr) => {{
        #[allow(unused_imports)]
        use $crate::call_log::{DoesNotPrint as _, Prints as _};
        (&$crate::call_log::Shown(&$value)).text()
    }};
}

pub struct Shown<'a, T: ?Sized>(pub &'a T);

pub trait Prints {
    fn text(&self) -> Option<String>;
}

impl<T: Debug + ?Sized> Prints for Shown<'_, T> {
    fn text(&self) -> Option<String> {
        let starts = LOG.try_with(|log| {
            let mut log = log.borrow_mut();
            let starts = log.out.is_some() && !log.printing;
            log.printing |= starts;
            starts
        });
        if !starts.unwrap_or(false) {
            return None;
        }
        let mut cut = Cut { text: String::new(), left: LONGEST_VALUE };
        let was_cut = write!(cut, "{:?}", self.0).is_err();
        let _ = LOG.try_with(|log| log.borrow_mut().printing = false);
        if was_cut {
            cut.text.push('…');
        }
        Some(cut.text)
    }
}

pub trait DoesNotPrint {
    fn text(&self) -> Option<String>;
}

impl<T: ?Sized> DoesNotPrint for &Shown<'_, T> {
    fn text(&self) -> Option<String> {
        None
    }
}

/// Text on one line that refuses what comes after its limit, so a long value
/// stops printing there.
struct Cut {
    text: String,
    left: usize,
}

impl std::fmt::Write for Cut {
    fn write_str(&mut self, more: &str) -> std::fmt::Result {
        for c in more.chars() {
            if self.left == 0 {
                return Err(std::fmt::Error);
            }
            self.left -= 1;
            self.text.push(if c.is_control() { ' ' } else { c });
        }
        Ok(())
    }
}
