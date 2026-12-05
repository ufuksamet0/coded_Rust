//! A single owned model-discovery worker with latest-request-wins semantics.
//! At most one request runs, one awaits service and one response is retained.
use crate::{
    CodedError, ErrorCode, Result, catalog::ModelInfo, config::CodedConfig,
    discovery::ModelDiscovery,
};
use std::sync::{Arc, Condvar, Mutex};
use tokio_util::sync::CancellationToken;

struct Request {
    generation: u64,
    config: CodedConfig,
    connected_only: bool,
    cancel: CancellationToken,
}
struct Slot {
    generation: u64,
    pending: Option<Request>,
    active: Option<CancellationToken>,
    response: Option<Result<Vec<ModelInfo>>>,
    stopping: bool,
}
struct Shared {
    slot: Mutex<Slot>,
    wake: Condvar,
}
/// Nonblocking frontend handle; no Tokio runtime is required on the UI thread.
pub struct ModelClient {
    shared: Arc<Shared>,
}
impl ModelClient {
    pub fn spawn() -> Result<Self> {
        let shared = Arc::new(Shared {
            slot: Mutex::new(Slot {
                generation: 0,
                pending: None,
                active: None,
                response: None,
                stopping: false,
            }),
            wake: Condvar::new(),
        });
        let owner = shared.clone();
        std::thread::Builder::new()
            .name("coded-models".into())
            .spawn(move || worker(owner))
            .map_err(|e| {
                CodedError::caused_by(
                    ErrorCode::Unknown,
                    "Could not start model discovery worker.",
                    e,
                )
            })?;
        Ok(Self { shared })
    }
    /// Replace any queued request and cancel the active one. Obsolete responses
    /// cannot replace a newer configuration's catalog, even if cancellation races.
    pub fn refresh(&self, config: CodedConfig, connected_only: bool) -> Result<()> {
        let mut slot = self.shared.slot.lock().map_err(|_| {
            CodedError::new(ErrorCode::Unknown, "Model discovery state is unavailable.")
        })?;
        if slot.stopping {
            return Err(CodedError::new(
                ErrorCode::Unknown,
                "Model discovery worker stopped.",
            ));
        }
        slot.generation = slot.generation.wrapping_add(1);
        if let Some(cancel) = slot.active.take() {
            cancel.cancel();
        }
        let generation = slot.generation;
        slot.pending = Some(Request {
            generation,
            config,
            connected_only,
            cancel: CancellationToken::new(),
        });
        slot.response = None;
        self.shared.wake.notify_one();
        Ok(())
    }
    pub fn poll(&self) -> Result<Option<Vec<ModelInfo>>> {
        let mut slot = self.shared.slot.lock().map_err(|_| {
            CodedError::new(ErrorCode::Unknown, "Model discovery state is unavailable.")
        })?;
        slot.response.take().transpose()
    }
}
impl Drop for ModelClient {
    fn drop(&mut self) {
        if let Ok(mut slot) = self.shared.slot.lock() {
            slot.stopping = true;
            slot.pending = None;
            if let Some(cancel) = slot.active.take() {
                cancel.cancel();
            }
            self.shared.wake.notify_one();
        }
    }
}
fn worker(shared: Arc<Shared>) {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    let discovery = ModelDiscovery::new();
    let (runtime, discovery) = match (runtime, discovery) {
        (Ok(runtime), Ok(discovery)) => (runtime, discovery),
        (runtime, discovery) => {
            let message = match runtime {
                Err(e) => format!("Could not initialize model runtime: {e}"),
                Ok(_) => discovery.err().map(|e| e.message).unwrap_or_default(),
            };
            if let Ok(mut slot) = shared.slot.lock() {
                slot.stopping = true;
                slot.response = Some(Err(CodedError::new(ErrorCode::Unknown, message)));
            }
            return;
        }
    };
    loop {
        let request = {
            let Ok(mut slot) = shared.slot.lock() else {
                return;
            };
            while slot.pending.is_none() && !slot.stopping {
                let Ok(next) = shared.wake.wait(slot) else {
                    return;
                };
                slot = next;
            }
            if slot.stopping {
                return;
            }
            let Some(request) = slot.pending.take() else {
                continue;
            };
            slot.active = Some(request.cancel.clone());
            request
        };
        let result = runtime.block_on(discovery.list(
            &request.config,
            request.connected_only,
            &request.cancel,
        ));
        let Ok(mut slot) = shared.slot.lock() else {
            return;
        };
        if slot.stopping {
            return;
        }
        if request.generation == slot.generation {
            slot.active = None;
            slot.response = Some(result);
        }
    }
}
