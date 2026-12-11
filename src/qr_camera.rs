//! Explicit, local camera capture. Only `start` launches the video-only helper.
use polymath_local_tools as core;
use std::collections::VecDeque;
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

const MAX_FRAME_BYTES: usize = 4 * 1024 * 1024;
const MAX_MESSAGE_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, serde::Deserialize)]
pub struct CameraDevice {
    pub id: String,
    pub name: String,
}

pub enum CameraEvent {
    Frame(core::ScanImage),
    Status(String),
    Error(String),
    Devices(Vec<CameraDevice>),
}

#[derive(Default)]
struct Mailbox {
    events: VecDeque<CameraEvent>,
    frame: Option<core::ScanImage>,
}

impl Mailbox {
    fn event(&mut self, event: CameraEvent) {
        if self.events.len() == 8 {
            self.events.pop_front();
        }
        self.events.push_back(event);
    }
}

pub struct Camera {
    child: Option<Child>,
    cancelled: Arc<AtomicBool>,
    mailbox: Arc<Mutex<Mailbox>>,
}

impl Camera {
    pub fn start(device_id: Option<&str>) -> Result<Self, String> {
        if !cfg!(target_os = "macos") {
            return Err(
                "Camera scanning is available in the Mac app. Open or paste an image instead."
                    .into(),
            );
        }
        let executable =
            std::env::current_exe().map_err(|e| format!("Cannot locate camera helper: {e}"))?;
        let helper = executable
            .parent()
            .ok_or("Cannot locate camera helper folder.")?
            .join("PolymathCamera");
        if !helper.is_file() {
            return Err(
                "The camera helper is missing from this build. Open or paste an image instead."
                    .into(),
            );
        }
        let mut command = Command::new(helper);
        command.arg("--camera-stream");
        if let Some(id) = device_id {
            command.arg("--device").arg(id);
        }
        Self::spawn(command)
    }

    fn spawn(mut command: Command) -> Result<Self, String> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Cannot start camera: {e}"))?;
        let Some(mut stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Camera helper has no output stream.".into());
        };
        let mailbox = Arc::new(Mutex::new(Mailbox::default()));
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_mailbox = Arc::clone(&mailbox);
        let worker_cancelled = Arc::clone(&cancelled);
        let spawn = std::thread::Builder::new()
            .name("qr-camera".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    receive(&mut stdout, &worker_mailbox, &worker_cancelled)
                }))
                .unwrap_or_else(|_| {
                    Err(
                        "Camera image decoding failed. Open an image or start the camera again."
                            .into(),
                    )
                });
                if !worker_cancelled.load(Ordering::Acquire)
                    && let Ok(mut mailbox) = worker_mailbox.lock()
                    && !worker_cancelled.load(Ordering::Acquire)
                {
                    mailbox.event(CameraEvent::Error(result.err().unwrap_or_else(|| {
                        "Camera stopped. Open an image or start the camera again.".into()
                    })));
                }
            });
        if let Err(error) = spawn {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("Cannot start camera worker: {error}"));
        }
        Ok(Self {
            child: Some(child),
            cancelled,
            mailbox,
        })
    }

    pub fn poll(&mut self) -> Option<CameraEvent> {
        let mut mailbox = self.mailbox.lock().ok()?;
        if self.cancelled.load(Ordering::Acquire) {
            return None;
        }
        mailbox
            .events
            .pop_front()
            .or_else(|| mailbox.frame.take().map(CameraEvent::Frame))
    }

    pub fn stop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
        if let Some(mut child) = self.child.take() {
            // Closing stdin also stops capture if the parent disappears. Kill
            // handles a permission prompt or a helper blocked in framework IO.
            child.stdin.take();
            let _ = child.kill();
            let _ = std::thread::Builder::new()
                .name("qr-camera-reap".into())
                .spawn(move || {
                    let _ = child.wait();
                });
        }
        if let Ok(mut mailbox) = self.mailbox.lock() {
            mailbox.frame = None;
            mailbox.events.clear();
        }
    }
}

impl Drop for Camera {
    fn drop(&mut self) {
        self.stop();
    }
}

#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Message {
    Status { message: String },
    Error { message: String },
    Devices { devices: Vec<CameraDevice> },
}

fn packet(reader: &mut impl Read) -> Result<Option<(u8, Vec<u8>)>, String> {
    let mut kind = [0];
    match reader.read(&mut kind) {
        Ok(0) => return Ok(None),
        Ok(_) => {}
        Err(e) => return Err(format!("Cannot read camera stream: {e}")),
    }
    let limit = match kind[0] {
        b'F' => MAX_FRAME_BYTES,
        b'J' => MAX_MESSAGE_BYTES,
        _ => return Err("Camera sent an unknown packet type.".into()),
    };
    let mut length = [0; 4];
    reader
        .read_exact(&mut length)
        .map_err(|_| "Camera sent a truncated packet header.")?;
    let length = u32::from_be_bytes(length) as usize;
    if length == 0 || length > limit {
        return Err("Camera sent an invalid packet length.".into());
    }
    let mut bytes = vec![0; length];
    reader
        .read_exact(&mut bytes)
        .map_err(|_| "Camera sent an incomplete packet.")?;
    Ok(Some((kind[0], bytes)))
}

fn receive(
    reader: &mut impl Read,
    mailbox: &Mutex<Mailbox>,
    cancelled: &AtomicBool,
) -> Result<(), String> {
    while !cancelled.load(Ordering::Acquire) {
        let Some((kind, bytes)) = packet(reader)? else {
            return Ok(());
        };
        if cancelled.load(Ordering::Acquire) {
            break;
        }
        if kind == b'F' {
            let frame = core::scan_image_bytes(&bytes)?;
            if let Ok(mut mailbox) = mailbox.lock()
                && !cancelled.load(Ordering::Acquire)
            {
                // One latest frame, never an unbounded queue of camera images.
                mailbox.frame = Some(frame);
            }
        } else {
            let message: Message = serde_json::from_slice(&bytes)
                .map_err(|_| "Camera sent an invalid status message.")?;
            let event = match message {
                Message::Status { message } => CameraEvent::Status(message),
                Message::Error { message } => return Err(message),
                Message::Devices { devices } => CameraEvent::Devices(devices),
            };
            if let Ok(mut mailbox) = mailbox.lock()
                && !cancelled.load(Ordering::Acquire)
            {
                mailbox.event(event);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn framed(kind: u8, bytes: &[u8]) -> Vec<u8> {
        let mut output = vec![kind];
        output.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        output.extend_from_slice(bytes);
        output
    }
    #[test]
    fn camera_protocol_rejects_oversized_unknown_and_truncated_packets() {
        for bytes in [
            vec![b'X'],
            vec![b'F', 0],
            vec![b'J', 0, 1, 0, 1],
            vec![b'F', 0, 0, 0, 0],
            vec![b'F', 0, 0, 0, 2, 1],
        ] {
            assert!(packet(&mut bytes.as_slice()).is_err());
        }
        assert!(packet(&mut [].as_slice()).unwrap().is_none());
    }
    #[test]
    fn camera_errors_and_cancellation_never_start_a_device() {
        let mailbox = Mutex::new(Mailbox::default());
        let cancelled = AtomicBool::new(false);
        let bytes = framed(
            b'J',
            br#"{"type":"error","message":"Camera permission denied."}"#,
        );
        assert_eq!(
            receive(&mut bytes.as_slice(), &mailbox, &cancelled).unwrap_err(),
            "Camera permission denied."
        );
        cancelled.store(true, Ordering::Release);
        assert!(receive(&mut [b'X'].as_slice(), &mailbox, &cancelled).is_ok());
    }
    #[test]
    fn camera_status_queue_is_bounded() {
        let mut mailbox = Mailbox::default();
        for n in 0..40 {
            mailbox.event(CameraEvent::Status(n.to_string()));
        }
        assert_eq!(mailbox.events.len(), 8);
        assert!(matches!(mailbox.events.front(), Some(CameraEvent::Status(s)) if s == "32"));
    }
    #[test]
    #[ignore = "Explicit compiled helper path; synthetic mode only, never activates a device"]
    fn synthetic_helper_frame_decodes_and_stop_discards_queued_events() {
        let path = std::env::var_os("POLYMATH_CAMERA_TEST_HELPER")
            .expect("Set explicit synthetic helper path");
        let mut command = Command::new(path);
        command.arg("--self-test");
        let mut camera = Camera::spawn(command).expect("synthetic helper starts");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut frame_seen = false;
        while std::time::Instant::now() < deadline {
            match camera.poll() {
                Some(CameraEvent::Frame(frame)) => {
                    assert_eq!((frame.result.width, frame.result.height), (320, 240));
                    assert_eq!(frame.result.status, "no-code");
                    assert!(frame.result.codes.is_empty());
                    frame_seen = true;
                    break;
                }
                Some(CameraEvent::Error(error)) => panic!("Synthetic camera failed: {error}"),
                _ => std::thread::sleep(std::time::Duration::from_millis(10)),
            }
        }
        camera.stop();
        assert!(frame_seen, "synthetic frame not received");
        assert!(
            camera.poll().is_none(),
            "stopped camera returned stale data"
        );
        camera.stop();
    }
}
