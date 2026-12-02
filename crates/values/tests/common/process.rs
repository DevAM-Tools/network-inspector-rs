// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Runs one child process of a test to its end within a timeout and returns its exit status, stdout, and stderr; the
//! child's stdin is empty, or carries a given input and then ends.
//!
//! Host effect: Contained — the child is a process the test owns: its stdin is empty or written by one named writer
//! thread, both output pipes are drained by two named reader threads, and on timeout it is killed and reaped, so no
//! process outlives the test. Nothing here reads or sets an environment variable.
//!
//! Host-only: WebAssembly cannot start a process, so `common` leaves this module out there (decision record
//! `docs/decisions/target-matrix.md`).

use std::io::{Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// What one child process reported: its exit status and everything it wrote to stdout and stderr.
#[derive(Debug)]
pub struct ProcessRun {
    /// Exit status of the child; success means exit code 0.
    pub status: ExitStatus,
    /// Everything the child wrote to stdout, read as UTF-8.
    pub stdout: String,
    /// Everything the child wrote to stderr, read as UTF-8; kept for the failure message.
    pub stderr: String,
}

/// The text a reader thread sends when its pipe has ended, or the read error as text.
type PipeText = Result<String, String>;

/// What the writer thread sends when the whole input is written and stdin is closed, or the write error as text.
type PipeWrite = Result<(), String>;

/// Starts `command` with an empty stdin and piped stdout and stderr, waits at most `timeout` for it to end, and returns
/// its run.
///
/// The stdio settings of `command` are replaced. Two named reader threads drain stdout and stderr, so neither pipe can
/// fill and stall the child; the end of both pipes marks the end of the child. The test thread waits on the reader
/// channels with the time left of `timeout`, so it neither sleeps nor polls.
///
/// # Errors
/// A text naming the program and the failure when `timeout` lies beyond the clock, the program cannot start, a reader
/// thread cannot start (the child is then killed), the run takes longer than `timeout` (the child is then killed and
/// reaped), or a pipe or the exit status cannot be read. Output that is not UTF-8 is a read failure.
///
/// # Related
/// - [`run_with_input`] — the same run with a stdin that carries an input.
pub fn run(command: Command, timeout: Duration) -> Result<ProcessRun, String> {
    run_child(command, None, timeout)
}

/// Same as [`run`], but the child's stdin carries `input` and then ends, as a file piped into the program would.
///
/// A named writer thread writes `input` and closes stdin, so neither a large input nor a child that reads late can
/// stall the test thread; the wait for the writer shares the deadline of `timeout`. `input` may be empty: stdin then
/// ends at once.
///
/// # Errors
/// The failures of [`run`]; also when the writer thread cannot start (the child is then killed) or stdin cannot be
/// written, for example because the child ended before it read the whole input.
pub fn run_with_input(command: Command, input: &[u8], timeout: Duration) -> Result<ProcessRun, String> {
    run_child(command, Some(input), timeout)
}

/// Runs `command` as [`run`] describes, with an empty stdin for `input` `None` and a stdin that carries `input` and
/// then ends for `Some`.
///
/// # Errors
/// The failures of [`run`] and [`run_with_input`].
fn run_child(mut command: Command, input: Option<&[u8]>, timeout: Duration) -> Result<ProcessRun, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let deadline = Instant::now()
        .checked_add(timeout)
        .ok_or_else(|| format!("timeout {timeout:?} for {program} lies beyond the clock"))?;
    let stdin = if input.is_some() { Stdio::piped() } else { Stdio::null() };
    let mut child = command
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("start {program}: {error}"))?;

    // Hand both output pipes to their reader threads, then stdin to its writer thread. A thread that cannot start ends
    // the run: kill and reap the child first, so it does not outlive the test.
    let threads =
        start_readers(&mut child).and_then(|readers| start_writer(&mut child, input).map(|writer| (readers, writer)));
    let ((stdout, stderr), writer) = match threads {
        Ok(receivers) => receivers,
        Err(error) => {
            let killed = child.kill();
            let reaped = child.wait();
            return Err(format!("{program}: {error}; kill: {killed:?}, wait: {reaped:?}"));
        }
    };

    // Bounded wait for both pipes to end. On timeout, kill and reap the child, so no process outlives the test.
    let (Some(stdout), Some(stderr)) = (receive(&stdout, deadline), receive(&stderr, deadline)) else {
        let killed = child.kill();
        let reaped = child.wait();
        return Err(format!(
            "{program} did not end within {timeout:?}; kill: {killed:?}, wait: {reaped:?}"
        ));
    };
    let status = child
        .wait()
        .map_err(|error| format!("exit status of {program}: {error}"))?;

    // The writer has ended once the child has: its pipe closed with the child at the latest. A write that failed means
    // the child did not get its whole input, so its output answers another question.
    if let Some(writer) = writer {
        let written = writer
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|error| format!("stdin writer of {program}: {error}"))?;
        written.map_err(|error| format!("stdin of {program}: {error}"))?;
    }
    Ok(ProcessRun {
        status,
        stdout: stdout.map_err(|error| format!("stdout of {program}: {error}"))?,
        stderr: stderr.map_err(|error| format!("stderr of {program}: {error}"))?,
    })
}

/// Takes the stdout and stderr pipes of `child` and starts one reader thread for each.
///
/// # Errors
/// A text naming the failure when a pipe is not piped or a reader thread cannot start.
fn start_readers(child: &mut Child) -> Result<(mpsc::Receiver<PipeText>, mpsc::Receiver<PipeText>), String> {
    let (Some(stdout_pipe), Some(stderr_pipe)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(String::from("stdout or stderr is not piped"));
    };
    let stdout = read_to_end("stdout", stdout_pipe)?;
    let stderr = read_to_end("stderr", stderr_pipe)?;
    Ok((stdout, stderr))
}

/// Takes the stdin pipe of `child` and starts a thread named `process-stdin` that writes a copy of `input` into it and
/// then closes it; returns the receiver of its result, or `None` for `input` `None` (stdin is then empty, not piped).
///
/// # Errors
/// A text naming the failure when stdin is not piped or the writer thread cannot start.
fn start_writer(child: &mut Child, input: Option<&[u8]>) -> Result<Option<mpsc::Receiver<PipeWrite>>, String> {
    let Some(input) = input else {
        return Ok(None);
    };
    let mut pipe = child.stdin.take().ok_or_else(|| String::from("stdin is not piped"))?;
    let input = input.to_vec();
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name(String::from("process-stdin"))
        .spawn(move || {
            // Dropping the pipe at the end of the thread closes stdin, so the child reads the end of its input.
            let written = pipe.write_all(&input).map_err(|error| error.to_string());
            // The receiver is gone only after a timeout; the result is then not needed.
            let _ = sender.send(written);
        })
        .map_err(|error| format!("start the stdin writer: {error}"))?;
    Ok(Some(receiver))
}

/// Starts a thread named `process-{name}` that reads `pipe` to its end, which comes when the child exits, and sends
/// the text.
///
/// # Errors
/// A text naming the failure when the thread cannot start.
fn read_to_end(name: &str, mut pipe: impl Read + Send + 'static) -> Result<mpsc::Receiver<PipeText>, String> {
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name(format!("process-{name}"))
        .spawn(move || {
            let mut text = String::new();
            let read = pipe
                .read_to_string(&mut text)
                .map(|_| text)
                .map_err(|error| error.to_string());
            // The receiver is gone only after a timeout; the text is then not needed.
            let _ = sender.send(read);
        })
        .map_err(|error| format!("start the {name} reader: {error}"))?;
    Ok(receiver)
}

/// Waits for the text of one reader until `deadline` and returns it; `None` when the deadline passed first or the
/// reader ended without sending.
fn receive(receiver: &mpsc::Receiver<PipeText>, deadline: Instant) -> Option<PipeText> {
    receiver
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .ok()
}
