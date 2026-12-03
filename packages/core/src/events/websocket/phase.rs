use crate::{Result, SdkError};
use std::{num::NonZeroU64, time::Duration};
use tokio::time::{Instant, Interval, MissedTickBehavior, interval_at, sleep_until};

pub(super) enum ConnectionPhase {
    WaitingForHello(Instant),
    WaitingForAuthentication {
        deadline: Instant,
        heartbeat_interval: NonZeroU64,
    },
    Authenticated(Heartbeat),
}

pub(super) struct Heartbeat {
    ticker: Interval,
    ack_pending: bool,
}

pub(super) enum ConnectionTimer {
    PhaseDeadline(&'static str),
    Heartbeat { ack_pending: bool },
}

impl ConnectionPhase {
    pub(super) fn await_hello(timeout: Duration) -> Result<Self> {
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or_else(|| SdkError::InvalidInput("网关 Hello 超时时间超出范围".into()))?;
        Ok(Self::WaitingForHello(deadline))
    }

    pub(super) fn await_authentication(
        timeout: Duration,
        heartbeat_interval: NonZeroU64,
    ) -> Result<Self> {
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or_else(|| SdkError::InvalidInput("网关鉴权超时时间超出范围".into()))?;
        Ok(Self::WaitingForAuthentication {
            deadline,
            heartbeat_interval,
        })
    }

    pub(super) fn complete_authentication(&mut self) -> Result<()> {
        let period = match self {
            Self::WaitingForHello(_) => {
                return Err(SdkError::WebSocket(
                    "收到 Hello 前网关已报告鉴权成功".into(),
                ));
            }
            Self::WaitingForAuthentication {
                heartbeat_interval, ..
            } => Duration::from_millis(heartbeat_interval.get()),
            Self::Authenticated(heartbeat) => heartbeat.ticker.period(),
        };
        let first_tick = Instant::now()
            .checked_add(period)
            .ok_or_else(|| SdkError::WebSocket("网关心跳间隔超出范围".into()))?;
        let mut ticker = interval_at(first_tick, period);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        *self = Self::Authenticated(Heartbeat {
            ticker,
            ack_pending: false,
        });
        Ok(())
    }

    pub(super) fn is_authenticated(&self) -> bool {
        matches!(self, Self::Authenticated(_))
    }

    pub(super) fn mark_heartbeat_sent(&mut self) {
        if let Self::Authenticated(heartbeat) = self {
            heartbeat.ack_pending = true;
        }
    }

    pub(super) fn acknowledge_heartbeat(&mut self) {
        if let Self::Authenticated(heartbeat) = self {
            heartbeat.ack_pending = false;
        }
    }

    pub(super) async fn wait_for_timer(&mut self) -> ConnectionTimer {
        match self {
            Self::WaitingForHello(deadline) => {
                sleep_until(*deadline).await;
                ConnectionTimer::PhaseDeadline("等待网关 Hello")
            }
            Self::WaitingForAuthentication { deadline, .. } => {
                sleep_until(*deadline).await;
                ConnectionTimer::PhaseDeadline("等待网关鉴权完成")
            }
            Self::Authenticated(heartbeat) => {
                heartbeat.ticker.tick().await;
                ConnectionTimer::Heartbeat {
                    ack_pending: heartbeat.ack_pending,
                }
            }
        }
    }
}
