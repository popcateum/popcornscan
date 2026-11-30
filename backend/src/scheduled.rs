use crate::api::Api;
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgPool};

#[derive(FromRow)]
struct ChainClock {
    mode: String,
    genesis_time: Option<i64>,
    current_slot: Option<i64>,
    updated_at: Option<DateTime<Utc>>,
    slots_per_epoch: i64,
    seconds_per_slot: i64,
}

#[derive(Serialize, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
enum Status {
    AwaitingSync,
    Stale,
    Ready,
}

#[derive(Serialize)]
pub(crate) struct Schedule {
    mode: String,
    status: Status,
    as_of: Option<DateTime<Utc>>,
    slots_per_epoch: i64,
    seconds_per_slot: i64,
    items: Vec<Slot>,
}

#[derive(Serialize)]
struct Slot {
    slot: i64,
    epoch: i64,
    position: i64,
    timestamp: DateTime<Utc>,
    starts_in_seconds: i64,
    proposer_index: Option<i64>,
}

impl ChainClock {
    fn schedule(self, now: DateTime<Utc>) -> Schedule {
        let mut schedule = Schedule {
            status: Status::AwaitingSync,
            as_of: self.updated_at,
            slots_per_epoch: self.slots_per_epoch,
            seconds_per_slot: self.seconds_per_slot,
            mode: self.mode,
            items: Vec::new(),
        };
        let (Some(genesis), Some(head), Some(updated)) =
            (self.genesis_time, self.current_slot, self.updated_at)
        else {
            return schedule;
        };
        let clock = if schedule.mode == "demo" {
            updated
        } else {
            now
        };
        let now_secs = clock.timestamp();
        let wall_slot = (now_secs - genesis).div_euclid(self.seconds_per_slot);
        // A node still catching up or no longer reporting a recent head cannot confirm this timetable.
        let heartbeat_age = now_secs - updated.timestamp();
        if wall_slot < head - 1
            || wall_slot.saturating_sub(head) > self.slots_per_epoch
            || heartbeat_age > 120.max(self.seconds_per_slot.saturating_mul(4))
        {
            schedule.status = Status::Stale;
            return schedule;
        }
        let last = head.max(wall_slot);
        schedule.as_of = Some(clock);
        schedule.status = Status::Ready;
        for offset in 1..=self.slots_per_epoch.min(64) {
            let Some(slot) = last.checked_add(offset) else {
                break;
            };
            let Some(unix) = slot
                .checked_mul(self.seconds_per_slot)
                .and_then(|s| s.checked_add(genesis))
            else {
                break;
            };
            let Some(timestamp) = DateTime::from_timestamp(unix, 0) else {
                break;
            };
            schedule.items.push(Slot {
                slot,
                epoch: slot / self.slots_per_epoch,
                position: slot % self.slots_per_epoch + 1,
                timestamp,
                starts_in_seconds: unix - now_secs,
                proposer_index: None,
            });
        }
        schedule
    }
}

pub(crate) async fn handler(State(db): State<PgPool>) -> Api<Schedule> {
    let clock: ChainClock = sqlx::query_as(
        "SELECT mode, genesis_time, current_slot, updated_at, slots_per_epoch, seconds_per_slot FROM chain_state WHERE id=1"
    ).fetch_one(&db).await?;
    Ok(Json(clock.schedule(Utc::now())))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(seconds: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(seconds, 0).unwrap()
    }
    fn clock(mode: &str) -> ChainClock {
        ChainClock {
            mode: mode.to_owned(),
            genesis_time: Some(1000),
            current_slot: Some(7),
            updated_at: Some(at(1022)),
            slots_per_epoch: 8,
            seconds_per_slot: 3,
        }
    }
    #[test]
    fn demo_clock_projects_across_epoch_boundary() {
        let result = clock("demo").schedule(at(77777));
        assert_eq!(result.status, Status::Ready);
        assert_eq!(result.items.len(), 8);
        let first = &result.items[0];
        assert_eq!(
            (
                first.epoch,
                first.slot,
                first.position,
                first.starts_in_seconds
            ),
            (1, 8, 1, 2)
        );
        assert_eq!(first.proposer_index, None);
    }
    #[test]
    fn live_clock_excludes_elapsed_slots_and_suppresses_stale_projection() {
        let fresh = clock("live").schedule(at(1029));
        assert_eq!(fresh.items[0].slot, 10);
        assert_eq!(fresh.items[0].starts_in_seconds, 1);
        let stale = clock("live").schedule(at(2222));
        assert_eq!(stale.status, Status::Stale);
        assert!(stale.items.is_empty());
        let mut waiting = clock("live");
        waiting.current_slot = None;
        assert_eq!(waiting.schedule(at(1022)).status, Status::AwaitingSync);
    }
}
