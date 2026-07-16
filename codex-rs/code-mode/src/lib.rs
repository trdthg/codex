mod remote_session;

#[cfg(not(all(target_arch = "riscv64", target_env = "musl")))]
mod cell_actor;
#[cfg(not(all(target_arch = "riscv64", target_env = "musl")))]
mod runtime;
#[cfg(not(all(target_arch = "riscv64", target_env = "musl")))]
mod service;
#[cfg(not(all(target_arch = "riscv64", target_env = "musl")))]
mod session_runtime;
#[cfg(all(target_arch = "riscv64", target_env = "musl"))]
mod unsupported;
#[cfg(not(all(target_arch = "riscv64", target_env = "musl")))]
mod v8_init;

#[cfg(not(all(target_arch = "riscv64", target_env = "musl")))]
pub(crate) type TaskFailureHandler = std::sync::Arc<dyn Fn(String) + Send + Sync>;

pub use codex_code_mode_protocol::*;
pub use remote_session::ProcessOwnedCodeModeSession;
pub use remote_session::ProcessOwnedCodeModeSessionProvider;
#[cfg(not(all(target_arch = "riscv64", target_env = "musl")))]
pub use service::InProcessCodeModeSession;
#[cfg(not(all(target_arch = "riscv64", target_env = "musl")))]
pub use service::InProcessCodeModeSessionProvider;
#[cfg(not(all(target_arch = "riscv64", target_env = "musl")))]
pub use service::NoopCodeModeSessionDelegate;
#[cfg(all(target_arch = "riscv64", target_env = "musl"))]
pub use unsupported::InProcessCodeModeSession;
#[cfg(all(target_arch = "riscv64", target_env = "musl"))]
pub use unsupported::InProcessCodeModeSessionProvider;
#[cfg(all(target_arch = "riscv64", target_env = "musl"))]
pub use unsupported::NoopCodeModeSessionDelegate;
#[cfg(all(target_arch = "riscv64", target_env = "musl"))]
pub use unsupported::V8JitMode;
#[cfg(all(target_arch = "riscv64", target_env = "musl"))]
pub use unsupported::initialize_v8;
#[cfg(not(all(target_arch = "riscv64", target_env = "musl")))]
pub use v8_init::V8JitMode;
#[cfg(not(all(target_arch = "riscv64", target_env = "musl")))]
pub use v8_init::initialize_v8;
