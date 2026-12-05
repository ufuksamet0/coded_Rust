use crate::{CodedError, ErrorCode, Result};
use std::{
    path::Path,
    process::Stdio,
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncRead, AsyncReadExt},
    process::Command,
    task::JoinHandle,
};
use tokio_util::sync::CancellationToken;

#[derive(Debug)]
pub struct ExecResult {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub aborted: bool,
    pub duration_ms: u64,
}

async fn capture(mut pipe: impl AsyncRead + Unpin, cap: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        match pipe.read(&mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let remaining = cap.saturating_sub(bytes.len());
                bytes.extend_from_slice(&buf[..n.min(remaining)]);
            }
        }
    }
    bytes
}

async fn kill_tree(child: &mut tokio::process::Child, pid: Option<u32>) {
    #[cfg(unix)]
    if let Some(pid) = pid
        && let Ok(pid) = i32::try_from(pid)
    {
        let _ = nix::sys::signal::killpg(
            nix::unistd::Pid::from_raw(pid),
            nix::sys::signal::Signal::SIGKILL,
        );
    }
    #[cfg(windows)]
    if let Some(pid) = pid {
        let mut cmd = Command::new("taskkill");
        cmd.args(["/pid", &pid.to_string(), "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        let _ = tokio::time::timeout(Duration::from_secs(5), cmd.status()).await;
    }
    let _ = child.start_kill();
}

async fn finish_capture(handle: JoinHandle<Vec<u8>>) -> Vec<u8> {
    let mut handle = handle;
    match tokio::time::timeout(Duration::from_secs(2), &mut handle).await {
        Ok(Ok(bytes)) => bytes,
        _ => {
            handle.abort();
            let _ = handle.await;
            vec![]
        }
    }
}

pub async fn execute(
    program: &str,
    args: &[String],
    cwd: &Path,
    timeout_ms: u64,
    cap: usize,
    cancel: &CancellationToken,
) -> Result<ExecResult> {
    if cancel.is_cancelled() {
        return Err(CodedError::new(ErrorCode::Aborted, "Aborted by the user."));
    }
    let started = Instant::now();
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(cwd)
        .envs([
            ("NO_COLOR", "1"),
            ("FORCE_COLOR", "0"),
            ("GIT_PAGER", "cat"),
            ("PAGER", "cat"),
            ("CODED", "1"),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    command.process_group(0);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            return Ok(ExecResult {
                code: None,
                stdout: String::new(),
                stderr: format!("Failed to start command: {e}"),
                timed_out: false,
                aborted: false,
                duration_ms: started.elapsed().as_millis() as u64,
            });
        }
    };
    let pid = child.id();
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| CodedError::tool("Missing stdout pipe"))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| CodedError::tool("Missing stderr pipe"))?;
    let out_task = tokio::spawn(capture(stdout, cap));
    let err_task = tokio::spawn(capture(stderr, cap));
    let deadline = tokio::time::sleep(Duration::from_millis(timeout_ms));
    tokio::pin!(deadline);
    let mut timed_out = false;
    let mut aborted = false;
    let status = tokio::select! {
        _=cancel.cancelled()=>{aborted=true;None},
        _=&mut deadline=>{timed_out=true;None},
        status=child.wait()=>status.ok(),
    };
    // A parent can exit while descendants retain the pipes. Keep timeout/cancellation active.
    if !timed_out && !aborted {
        while !(out_task.is_finished() && err_task.is_finished()) {
            tokio::select! {
                _=cancel.cancelled()=>{aborted=true;break;},
                _=&mut deadline=>{timed_out=true;break;},
                _=tokio::time::sleep(Duration::from_millis(5))=>{},
            }
        }
    }
    if timed_out || aborted {
        kill_tree(&mut child, pid).await;
        let _ = child.wait().await;
    }
    let (out, err) = tokio::join!(finish_capture(out_task), finish_capture(err_task));
    Ok(ExecResult {
        code: status.and_then(|s| s.code()),
        stdout: String::from_utf8_lossy(&out).into_owned(),
        stderr: String::from_utf8_lossy(&err).into_owned(),
        timed_out,
        aborted,
        duration_ms: started.elapsed().as_millis() as u64,
    })
}

pub async fn run_shell(
    command: &str,
    cwd: &Path,
    timeout_ms: u64,
    cancel: &CancellationToken,
) -> Result<ExecResult> {
    #[cfg(windows)]
    let (program, args) = (
        std::env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".into()),
        vec!["/d".into(), "/s".into(), "/c".into(), command.into()],
    );
    #[cfg(not(windows))]
    let (program, args) = (
        std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".into()),
        vec!["-lc".into(), command.into()],
    );
    execute(&program, &args, cwd, timeout_ms, 300_000, cancel).await
}
