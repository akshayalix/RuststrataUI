//! Spawns `rust.exe`, captures its stdout/stderr line-by-line into events,
//! exposes a stdin pipe for interactive `chat`, and kills the whole process
//! tree on stop.

use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Instant,
};

use anyhow::{Context, Result};
use crossbeam_channel::{Receiver, Sender, unbounded};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

#[derive(Debug)]
pub enum EngineEvent {
    Line {
        stream: Stream,
        text: String,
        /// When the line was read; reserved for future rate/timing analysis.
        #[allow(dead_code)]
        at: Instant,
    },
    Exited {
        code: Option<i32>,
    },
}

/// Read lines from one child pipe and forward them as events until EOF or error.
fn spawn_line_reader<R: std::io::Read + Send + 'static>(
    stream: Stream,
    reader: R,
    tx: Sender<EngineEvent>,
) {
    std::thread::spawn(move || {
        let mut lines = BufReader::new(reader).lines();
        while let Some(line) = lines.next() {
            match line {
                Ok(line) => {
                    if tx
                        .send(EngineEvent::Line {
                            stream,
                            text: line,
                            at: Instant::now(),
                        })
                        .is_err()
                    {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
}

pub struct EngineRun {
    pub pid: u32,
    /// Full argv of the running engine; reserved for a future "show command" view.
    #[allow(dead_code)]
    pub argv: Vec<String>,
    /// Engine start time; reserved for future uptime display.
    #[allow(dead_code)]
    pub started: Instant,
    /// Set when the user pressed Stop, so the exit event can say "stopped".
    pub stopping: Arc<AtomicBool>,
    rx: Receiver<EngineEvent>,
    stdin: Option<std::process::ChildStdin>,
}

impl EngineRun {
    /// Spawn the engine with piped stdio. `args` are the options *after* the
    /// subcommand (the subcommand itself is `args[0]`).
    pub fn spawn(exe: &str, args: &[String]) -> Result<Self> {
        let mut cmd = Command::new(exe);
        cmd.args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: no console window flashes for the child.
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd
            .spawn()
            .with_context(|| format!("spawning {exe}"))?;
        let pid = child.id();

        let stdin = child.stdin.take();
        let stdout = child.stdout.take().context("child has no stdout")?;
        let stderr = child.stderr.take().context("child has no stderr")?;

        let (tx, rx) = unbounded();
        spawn_line_reader(Stream::Stdout, stdout, tx.clone());
        spawn_line_reader(Stream::Stderr, stderr, tx.clone());

        // Waiter thread: owns the Child and reports termination exactly once.
        let tx_wait = tx.clone();
        let stopping = Arc::new(AtomicBool::new(false));
        let stopping_wait = stopping.clone();
        std::thread::spawn(move || {
            let status = child.wait();
            let _ = tx_wait.send(EngineEvent::Exited {
                code: status.ok().and_then(|s| s.code()),
            });
            let _ = stopping_wait; // keep the flag alive for the run struct
        });
        drop(tx);

        Ok(Self {
            pid,
            argv: args.to_vec(),
            started: Instant::now(),
            stopping,
            rx,
            stdin,
        })
    }

    /// Non-blocking drain of all pending events.
    pub fn drain(&self) -> Vec<EngineEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            out.push(ev);
        }
        out
    }

    /// Write one line to the engine's stdin (interactive `chat`).
    pub fn write_stdin(&mut self, line: &str) -> Result<()> {
        let w = self.stdin.as_mut().context("engine has no stdin pipe")?;
        writeln!(w, "{line}")?;
        w.flush()?;
        Ok(())
    }

    /// Terminate the engine. On Windows this kills the whole process tree
    /// (rpc-worker children included); elsewhere it falls back to `kill`.
    pub fn stop(&self) {
        self.stopping.store(true, Ordering::Relaxed);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let _ = Command::new("taskkill")
                .args(["/PID", &self.pid.to_string(), "/T", "/F"])
                // CREATE_NO_WINDOW: taskkill is a console app; without this a
                // console window flashes on screen every time Stop is pressed.
                .creation_flags(0x0800_0000)
                .status();
        }
        #[cfg(not(windows))]
        {
            let _ = Command::new("kill")
                .arg(format!("-{}", self.pid))
                .status();
        }
    }
}
