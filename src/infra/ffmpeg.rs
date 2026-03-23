use std::{sync::mpsc::Sender, time::Instant};

use anyhow::Result;
use chrono::Utc;
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::Command,
};
use tokio_util::sync::CancellationToken;

use crate::domain::job::{JobProgress, JobRecord, JobSpec, JobState};

#[derive(Debug)]
pub enum JobWorkerEvent {
    Progress(JobProgress),
    Log(String),
    Completed(JobRecord),
}

pub async fn run_job(
    spec: JobSpec,
    sender: Sender<JobWorkerEvent>,
    cancellation_token: CancellationToken,
) -> Result<()> {
    let started_at = Utc::now();
    let start_instant = Instant::now();

    let mut command = Command::new(&spec.command.program);
    command.args(&spec.command.args);
    command.stdout(std::process::Stdio::piped());
    command.stderr(std::process::Stdio::piped());

    let mut child = command.spawn()?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let progress_sender = sender.clone();
    let duration_hint = spec.duration_hint;

    let stdout_task = tokio::spawn(async move {
        if let Some(stdout) = stdout {
            let mut reader = BufReader::new(stdout).lines();
            let mut buffer = std::collections::HashMap::<String, String>::new();
            while let Ok(Some(line)) = reader.next_line().await {
                if let Some((key, value)) = line.split_once('=') {
                    if key == "progress" {
                        let progress = parse_progress(
                            &buffer,
                            duration_hint,
                            start_instant.elapsed().as_secs_f64(),
                        );
                        let _ = progress_sender.send(JobWorkerEvent::Progress(progress));
                        buffer.clear();
                    } else {
                        buffer.insert(key.to_string(), value.to_string());
                    }
                }
            }
        }
    });

    let log_sender = sender.clone();
    let stderr_task = tokio::spawn(async move {
        if let Some(stderr) = stderr {
            let mut reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let _ = log_sender.send(JobWorkerEvent::Log(line));
            }
        }
    });

    let state = tokio::select! {
        status = child.wait() => {
            let status = status?;
            if status.success() {
                JobState::Succeeded
            } else {
                JobState::Failed
            }
        }
        _ = cancellation_token.cancelled() => {
            let _ = child.kill().await;
            JobState::Cancelled
        }
    };

    let _ = stdout_task.await;
    let _ = stderr_task.await;

    let summary = match state {
        JobState::Succeeded => "Job completed successfully".to_string(),
        JobState::Failed => "FFmpeg exited with a non-zero status".to_string(),
        JobState::Cancelled => "Job cancelled".to_string(),
        JobState::Pending | JobState::Running => "Unexpected terminal state".to_string(),
    };

    let record = JobRecord {
        id: spec.id,
        operation_label: spec.operation_label.clone(),
        command: spec.command.display.clone(),
        started_at,
        finished_at: Utc::now(),
        state,
        input_paths: spec.input_paths.clone(),
        output_paths: spec.output_paths.clone(),
        summary,
        logs: Vec::new(),
    };
    let _ = sender.send(JobWorkerEvent::Completed(record));

    Ok(())
}

fn parse_progress(
    map: &std::collections::HashMap<String, String>,
    duration_hint: Option<f64>,
    elapsed_seconds: f64,
) -> JobProgress {
    let out_time_seconds = map
        .get("out_time_ms")
        .and_then(|value| value.parse::<f64>().ok())
        .map(|value| value / 1_000_000.0)
        .or_else(|| {
            map.get("out_time")
                .and_then(|value| parse_ffmpeg_time(value))
        });
    let percent = duration_hint
        .zip(out_time_seconds)
        .map(|(duration, current)| (current / duration * 100.0).clamp(0.0, 100.0));
    let eta_seconds = duration_hint
        .zip(out_time_seconds)
        .and_then(|(duration, current)| {
            if current > 0.0 {
                Some((duration - current).max(0.0))
            } else {
                None
            }
        });

    JobProgress {
        percent,
        frame: map.get("frame").and_then(|value| value.parse().ok()),
        fps: map.get("fps").and_then(|value| value.parse().ok()),
        bitrate: map.get("bitrate").cloned(),
        output_size_bytes: map.get("total_size").and_then(|value| value.parse().ok()),
        elapsed_seconds: Some(elapsed_seconds),
        eta_seconds,
        status: map
            .get("progress")
            .cloned()
            .unwrap_or_else(|| "continue".to_string()),
    }
}

fn parse_ffmpeg_time(value: &str) -> Option<f64> {
    let mut parts = value.split(':');
    let hours = parts.next()?.parse::<f64>().ok()?;
    let minutes = parts.next()?.parse::<f64>().ok()?;
    let seconds = parts.next()?.parse::<f64>().ok()?;
    Some(hours * 3600.0 + minutes * 60.0 + seconds)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{parse_ffmpeg_time, parse_progress};

    #[test]
    fn parses_ffmpeg_clock() {
        let seconds = parse_ffmpeg_time("00:01:02.50").expect("parsed");
        assert!((seconds - 62.5).abs() < f64::EPSILON);
    }

    #[test]
    fn derives_percent_when_duration_is_known() {
        let mut map = HashMap::new();
        map.insert("frame".into(), "120".into());
        map.insert("fps".into(), "30.0".into());
        map.insert("out_time_ms".into(), "5000000".into());
        let progress = parse_progress(&map, Some(10.0), 5.0);
        assert_eq!(progress.frame, Some(120));
        assert_eq!(progress.percent, Some(50.0));
        assert_eq!(progress.eta_seconds, Some(5.0));
    }
}
