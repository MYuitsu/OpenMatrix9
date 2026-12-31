// SPDX-License-Identifier: LGPL-2.1-or-later
use super::*;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

#[derive(Clone, Copy)]
pub(crate) enum Sample {
    Press([f64; 2]),
    Move([f64; 2], bool),
}
impl Sample {
    fn apply(self, stroke: &mut Stroke) -> Result<bool> {
        match self {
            Self::Press(pos) => stroke.dab(pos),
            Self::Move(pos, release) => stroke.advance(pos, release),
        }
    }
}
enum Message {
    Sample(u64, Sample),
    Finish,
}
pub(super) struct Worker {
    input: mpsc::SyncSender<Message>,
    result: mpsc::Receiver<Result<(Stroke, Option<Mesh>)>>,
    latest: Arc<Mutex<Option<(u64, Stroke)>>>,
    cancel: Arc<AtomicBool>,
    sent: u64,
    received: u64,
}
impl Worker {
    pub fn start(
        mut exact: Stroke,
        memory: Arc<ExternalMemoryReservation>,
        prepare: impl FnOnce(&mut Stroke) -> Result<()> + Send + 'static,
    ) -> Result<Self> {
        let (input, rx) = mpsc::sync_channel(4096);
        let (tx, result) = mpsc::sync_channel(1);
        let latest = Arc::new(Mutex::new(None));
        let updates = latest.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        std::thread::Builder::new()
            .name("lamynus-dyntopo-stroke".into())
            .spawn(move || {
                let _owner = memory;
                let evaluate = || -> Result<(Stroke, Option<Mesh>)> {
                    if stop.load(Ordering::Acquire) {
                        return Err(Error::Canceled);
                    }
                    prepare(&mut exact)?;
                    let mut message = rx.recv().map_err(|_| Error::Canceled)?;
                    loop {
                        if stop.load(Ordering::Acquire) {
                            return Err(Error::Canceled);
                        }
                        let Message::Sample(seq, sample) = message else {
                            let mesh = exact.finish_dynamic_mesh()?;
                            return Ok((exact, mesh));
                        };
                        sample.apply(&mut exact)?;
                        match rx.try_recv() {
                            Ok(next) => message = next,
                            Err(mpsc::TryRecvError::Disconnected) => return Err(Error::Canceled),
                            Err(mpsc::TryRecvError::Empty) => {
                                if !matches!(sample, Sample::Move(_, true)) {
                                    let frame = exact.fixed_topology_preview();
                                    *updates.lock().unwrap_or_else(|e| e.into_inner()) =
                                        Some((seq, frame));
                                }
                                message = rx.recv().map_err(|_| Error::Canceled)?;
                            }
                        }
                    }
                };
                let _ = tx.send(evaluate());
            })
            .map_err(|_| Error::Budget("Dyntopo stroke worker"))?;
        Ok(Self {
            input,
            result,
            latest,
            cancel,
            sent: 0,
            received: 0,
        })
    }
    fn enqueue(&mut self, sample: Sample) -> Result<()> {
        let seq = self.sent + 1;
        self.input
            .try_send(Message::Sample(seq, sample))
            .map_err(|e| match e {
                mpsc::TrySendError::Full(_) => Error::Budget("Dyntopo input queue"),
                mpsc::TrySendError::Disconnected(_) => Error::Canceled,
            })?;
        self.sent = seq;
        Ok(())
    }
    pub fn release(&mut self) -> Result<()> {
        self.input
            .try_send(Message::Finish)
            .map_err(|_| Error::Budget("Dyntopo input queue"))
    }
    pub fn try_result(&self) -> Result<Option<(Stroke, Option<Mesh>)>> {
        match self.result.try_recv() {
            Ok(result) => result.map(Some),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => Err(Error::Canceled),
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

impl Active {
    pub(crate) fn sample(&mut self, sample: Sample) -> Result<bool> {
        if let Some(region) = &mut self.region {
            let Sample::Move(pos, finish) = sample else {
                return Ok(false);
            };
            region.extend(pos);
            if !finish {
                return Ok(false);
            }
            let mut strokes = vec![&mut self.stroke];
            strokes.extend(self.companions.iter_mut().map(|m| &mut m.stroke));
            return Stroke::mask_region(&mut strokes, region, self.free);
        }
        if let Some(job) = &mut self.dynamic {
            job.enqueue(sample)?;
        }
        if self.free {
            let mut strokes = vec![&mut self.stroke];
            strokes.extend(self.companions.iter_mut().map(|m| &mut m.stroke));
            return match sample {
                Sample::Press(p) => Stroke::free_sample(&mut strokes, p, None),
                Sample::Move(p, end) => Stroke::free_sample(&mut strokes, p, Some(end)),
            };
        }
        let mut changed = sample.apply(&mut self.stroke)?;
        for m in &mut self.companions {
            changed |= sample.apply(&mut m.stroke)?;
        }
        Ok(changed)
    }
    pub(crate) fn sync_dynamic(&mut self) -> Result<(bool, bool)> {
        let Some(job) = &mut self.dynamic else {
            return Ok((false, false));
        };
        if let Ok(result) = job.result.try_recv() {
            return Err(result.err().unwrap_or(Error::Canceled));
        }
        let frame = job.latest.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some((seq, stroke)) = frame
            && seq == job.sent
        {
            let new_topology = self.stroke.topology_revision() != stroke.topology_revision();
            job.received = seq;
            self.stroke = stroke;
            return Ok((new_topology, false));
        }
        Ok((false, job.received < job.sent))
    }
}
