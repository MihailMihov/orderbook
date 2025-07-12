use crate::bootstrap::bootstrap;
use crate::error::Result;

use types::binance::{BinanceDepthMessage, BinanceDepthSnapshot, BinanceDepthUpdate};

use futures_util::{FutureExt, Stream};
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::sync::mpsc;

type BootstrapFuture = Pin<
    Box<
        dyn Future<Output = Result<(BinanceDepthSnapshot, mpsc::Receiver<BinanceDepthUpdate>)>>
            + Send
            + 'static,
    >,
>;

fn make_bootstrap_future(symbol: String) -> BootstrapFuture {
    bootstrap(symbol).boxed()
}

enum Phase {
    Initializing {
        fut: BootstrapFuture,
    },
    Streaming {
        rx: mpsc::Receiver<BinanceDepthUpdate>,
        last_update_id: u64,
    },
}

pub struct DepthStream {
    symbol: String,
    phase: Phase,
}

impl DepthStream {
    pub async fn spawn(symbol: String) -> Self {
        let fut = make_bootstrap_future(symbol.clone());
        Self {
            symbol,
            phase: Phase::Initializing { fut },
        }
    }
}

impl Stream for DepthStream {
    type Item = Result<BinanceDepthMessage>;

    #[tracing::instrument(skip_all, fields(symbol = %self.symbol))]
    fn poll_next(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<BinanceDepthMessage>>> {
        let this = self.get_mut();

        match &mut this.phase {
            Phase::Initializing { fut } => {
                let (snapshot, rx) = match futures_util::ready!(fut.as_mut().poll(cx)) {
                    Ok(result) => result,
                    Err(e) => {
                        tracing::error!("Bootstrap future returned error.");
                        return Poll::Ready(Some(Err(e.into())));
                    }
                };

                let last_update_id = snapshot.last_update_id;
                this.phase = Phase::Streaming { rx, last_update_id };
                tracing::info!(
                    snapshot_last_update_id = last_update_id,
                    "Binance stream initialized with snapshot."
                );

                Poll::Ready(Some(Ok(BinanceDepthMessage::Reset(snapshot))))
            }

            Phase::Streaming { rx, last_update_id } => {
                match futures_util::ready!(rx.poll_recv(cx)) {
                    Some(depth_update) => {
                        if *last_update_id + 1 < depth_update.first_update_id {
                            tracing::warn!(
                                "DepthUpdate gap detected [{}; {}]. Setting Binance stream to Initializing phase.",
                                last_update_id,
                                depth_update.first_update_id
                            );
                            this.phase = Phase::Initializing {
                                fut: make_bootstrap_future(this.symbol.clone()),
                            };

                            return Poll::Pending;
                        }

                        tracing::debug!(
                            delta_first_update_id = depth_update.first_update_id,
                            delta_last_update_id = depth_update.last_update_id,
                            "Binance stream received DepthUpdate."
                        );
                        *last_update_id = depth_update.last_update_id;
                        Poll::Ready(Some(Ok(BinanceDepthMessage::Delta(depth_update))))
                    }
                    None => {
                        tracing::warn!(
                            "WebSocket channel closed. Setting Binance stream to Initializing phase."
                        );
                        this.phase = Phase::Initializing {
                            fut: make_bootstrap_future(this.symbol.clone()),
                        };

                        Poll::Pending
                    }
                }
            }
        }
    }
}
