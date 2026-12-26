use super::Gallery;
use rune::{FramePixels, Tx, WakeKey};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, SyncSender};
use std::time::{Duration, Instant};

const FRAME_MS: u64 = 40;
const END: u64 = 8000;
const WAKE: WakeKey = WakeKey::new(3);

pub struct Recording {
    frames: SyncSender<(u64, FramePixels)>,
    start: Option<Instant>,
    next: u64,
    step: usize,
    pending: bool,
}

impl Recording {
    pub fn new(path: PathBuf) -> (Self, std::thread::JoinHandle<io::Result<()>>) {
        let (frames, rx) = mpsc::sync_channel(4);
        let writer = std::thread::spawn(move || encode(path, rx));
        (
            Self {
                frames,
                start: None,
                next: 0,
                step: 0,
                pending: false,
            },
            writer,
        )
    }

    pub fn poll(&mut self, s: &mut Gallery, tx: &mut Tx) -> bool {
        if self.pending {
            return false;
        }
        let ms = self.start.map_or(0, |t| t.elapsed().as_millis() as u64);
        if ms < self.next {
            tx.wake_after_key(WAKE, Duration::from_millis(self.next - ms));
            return false;
        }
        let times = [500, 1500, 2200, 3100, 3800, 4400, 5600, 6200, 7100];
        while self.step < times.len() && ms >= times[self.step] {
            match self.step {
                0 => {
                    s.toggle();
                    s.password.set_revealed(true);
                    s.draft = rune::TextEdit::new("Project backup");
                    s.include = true;
                    s.folder = 1;
                    s.replace = true;
                    s.zip = true;
                    s.compression = 65.;
                    s.notes = rune::TextEdit::new("Weekly snapshot");
                    s.destination = 1;
                    s.schedule = 1;
                    s.help = true;
                }
                1 => {
                    s.password.set_revealed(false);
                    s.reviewed = true;
                    for key in ["folders-light", "folders-dark"] {
                        tx.scroll_to_y(key, 105.);
                    }
                    s.notices.dismiss();
                }
                2 | 3 => {
                    s.toggle();
                    s.destination = self.step % 2;
                    s.replace = s.destination == 1;
                    if self.step == 2 {
                        s.archive_format.open();
                    } else {
                        s.archive_format.close();
                    }
                    s.compression = if s.destination == 0 { 20. } else { 90. };
                }
                4 => {
                    s.filter = rune::TextEdit::new("Downloads");
                    s.notify();
                }
                5 => {
                    for _ in 0..4 {
                        s.notify();
                    }
                }
                6 => {
                    s.filter = rune::TextEdit::default();
                    for key in ["folders-light", "folders-dark"] {
                        tx.scroll_to_y(key, 0.);
                    }
                    s.notices.dismiss();
                }
                7 => {
                    s.toggle();
                    s.help = false;
                    s.destination = 0;
                    s.schedule = 0;
                }
                _ => {
                    s.reset();
                    s.password = cloudiful_ui::secure_edit("demo-only");
                }
            }
            self.step += 1;
        }
        tx.animated();
        self.pending = true;
        self.next = (ms / FRAME_MS + 1) * FRAME_MS;
        if let Some(&due) = times.get(self.step) {
            self.next = self.next.min(due);
        }
        tx.capture_frame(move |s: &mut Gallery, result, tx| {
            let Some(r) = &mut s.recording else { return };
            r.pending = false;
            let Ok(frame) = result else {
                tx.quit();
                return;
            };
            r.start.get_or_insert_with(Instant::now);
            if r.frames.send((ms, frame)).is_err() || ms >= END {
                tx.quit();
            } else {
                tx.wake_after_key(WAKE, Duration::ZERO);
            }
        });
        true
    }
}

fn encode(path: PathBuf, rx: mpsc::Receiver<(u64, FramePixels)>) -> io::Result<()> {
    let (_, mut previous) = rx
        .recv()
        .map_err(|_| io::Error::other("No Gallery frames captured"))?;
    let size = (previous.width, previous.height);
    let mut child = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-n", "-f", "rawvideo", "-pix_fmt", "rgba", "-s"])
        .arg(format!("{}x{}", size.0, size.1))
        .arg("-framerate").arg((1000 / FRAME_MS).to_string())
        .args(["-i", "pipe:0", "-filter_complex"])
        .arg("scale=1240:-2:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse=dither=bayer:bayer_scale=4")
        .args(["-loop", "0", "-f", "gif"])
        .arg(path).stdin(Stdio::piped()).spawn()?;
    let mut pipe = child.stdin.take().unwrap();
    let result = (|| {
        let mut next = 0;
        for (ms, frame) in rx {
            if (frame.width, frame.height) != size {
                return Err(io::Error::other("Gallery resized during recording"));
            }
            while next < ms.min(END) {
                pipe.write_all(&previous.rgba)?;
                next += FRAME_MS;
            }
            if ms >= END {
                return Ok(());
            }
            previous = frame;
        }
        Err(io::Error::other("Gallery recording interrupted"))
    })();
    drop(pipe);
    let status = child.wait()?;
    result?;
    if !status.success() {
        return Err(io::Error::other("FFmpeg failed"));
    }
    Ok(())
}
