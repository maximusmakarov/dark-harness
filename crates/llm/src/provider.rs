use std::pin::Pin;

use async_trait::async_trait;
use futures_util::Stream;
use tokio_util::sync::CancellationToken;

use crate::{LlmError, Request, StreamChunk};

/// Normalized chunk stream returned by every adapter.
pub type ChunkStream = Pin<Box<dyn Stream<Item = Result<StreamChunk, LlmError>> + Send>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub tools: bool,
    pub vision: bool,
    pub audio: bool,
    pub reasoning: bool,
}

impl Default for Capabilities {
    fn default() -> Self {
        Self {
            tools: true,
            vision: false,
            audio: false,
            reasoning: true,
        }
    }
}

/// A model provider.
///
/// Implementations are cheap to clone through `Arc` and are shared between
/// sessions. Cancellation is cooperative: adapters must stop reading and
/// return [`LlmError::Cancelled`] when the token fires.
#[async_trait]
pub trait LlmProvider: Send + Sync {
    fn name(&self) -> &str;
    fn model(&self) -> &str;
    fn capabilities(&self) -> Capabilities;

    /// True only for the placeholder adapter that stands in for a provider
    /// without a usable credential. `serve` starts with it on a clean home and
    /// swaps in the real adapter when a key is saved; `GET /v1/setup` reports
    /// it as `needs_provider`.
    fn is_unconfigured(&self) -> bool {
        false
    }

    /// The configured provider route this adapter was built for when the
    /// router knows it (`deepseek-official`, a hand-declared gateway id, ...).
    /// Adapters built directly, and test doubles, leave it `None`.
    ///
    /// Adapter `name()` values are historical (`deepseek` for both DeepSeek
    /// routes), so the server reads this to report the route that is actually
    /// live, including `serve --provider` overrides.
    fn route(&self) -> Option<&str> {
        None
    }

    async fn stream(
        &self,
        request: Request,
        cancel: CancellationToken,
    ) -> Result<ChunkStream, LlmError>;
}
