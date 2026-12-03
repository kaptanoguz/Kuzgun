//! Local reminders for a message the reader wants to come back to.
//!
//! A reminder never sends anything. It stores the chat and the message id,
//! and when it is due Kuzgun shows a notification and an in-app note. The
//! message body is not kept here: the notification names the chat, and a
//! click opens the message.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

/// How soon a reminder set now should fire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    FifteenMinutes,
    OneHour,
    Tomorrow,
}

impl When {
    /// Unix seconds when a reminder chosen at `now` is due.
    ///
    /// Fifteen minutes and one hour are durations. Tomorrow is 09:00 in
    /// `zone` on the next local calendar day, so a reminder set in the
    /// evening still lands in the morning rather than twenty-four hours on.
    pub fn due(self, now: i64, zone: &TimeZone) -> i64 {
        match self {
            Self::FifteenMinutes => now.saturating_add(15 * 60),
            Self::OneHour => now.saturating_add(60 * 60),
            Self::Tomorrow => tomorrow_morning(now, zone),
        }
    }
}

/// One pending reminder. Identifiers only: the body stays in the archive.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reminder {
    pub chat: String,
    pub message: String,
    /// Unix seconds.
    pub due: i64,
}

/// How many reminders one account keeps. A new one past this is refused;
/// replacing the time of an existing message still works.
pub const LIMIT: usize = 64;

/// Inserts `reminder`, or moves the existing one for the same message.
///
/// Returns false when the list is already at [`LIMIT`] and this message
/// had no reminder yet.
pub fn upsert(reminders: &mut Vec<Reminder>, reminder: Reminder) -> bool {
    if let Some(existing) = reminders
        .iter_mut()
        .find(|row| row.chat == reminder.chat && row.message == reminder.message)
    {
        existing.due = reminder.due;
        return true;
    }
    if reminders.len() >= LIMIT {
        return false;
    }
    reminders.push(reminder);
    true
}

/// Drops the reminder for one message. Returns whether there was one.
pub fn cancel(reminders: &mut Vec<Reminder>, chat: &str, message: &str) -> bool {
    let before = reminders.len();
    reminders.retain(|row| row.chat != chat || row.message != message);
    reminders.len() != before
}

/// Removes every reminder whose time has arrived, and returns them.
pub fn take_due(reminders: &mut Vec<Reminder>, now: i64) -> Vec<Reminder> {
    let mut due = Vec::new();
    reminders.retain(|reminder| {
        if reminder.due <= now {
            due.push(reminder.clone());
            false
        } else {
            true
        }
    });
    due
}

/// The soonest still-pending reminder, so the window can wake for it.
pub fn next_due(reminders: &[Reminder]) -> Option<i64> {
    reminders.iter().map(|reminder| reminder.due).min()
}

/// Whether a reminder notification may name the chat.
///
/// The app lock, a locked chat, and the "hide notification content" switch
/// all hide who the reminder is about. The click still opens the message
/// after the lock, the same way a message notification does.
pub fn shows_detail(app_locked: bool, notification_content: bool, chat_locked: bool) -> bool {
    !app_locked && notification_content && !chat_locked
}

/// 09:00 in `zone` on the calendar day after `now`.
fn tomorrow_morning(now: i64, zone: &TimeZone) -> i64 {
    let Some(timestamp) = Timestamp::from_second(now).ok() else {
        return now.saturating_add(24 * 60 * 60);
    };
    let zoned = timestamp.to_zoned(zone.clone());
    let Ok(tomorrow) = zoned.date().tomorrow() else {
        return now.saturating_add(24 * 60 * 60);
    };
    let Ok(morning) = tomorrow.at(9, 0, 0, 0).to_zoned(zone.clone()) else {
        return now.saturating_add(24 * 60 * 60);
    };
    morning.timestamp().as_second()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(message: &str, due: i64) -> Reminder {
        Reminder {
            chat: "15550001111@s.whatsapp.net".into(),
            message: message.into(),
            due,
        }
    }

    #[test]
    fn durations_and_a_replaced_reminder_keep_one_row() {
        let zone = TimeZone::UTC;
        assert_eq!(When::FifteenMinutes.due(1_000, &zone), 1_000 + 15 * 60);
        assert_eq!(When::OneHour.due(1_000, &zone), 1_000 + 60 * 60);
        let mut reminders = Vec::new();
        assert!(upsert(&mut reminders, sample("a", 10)));
        assert!(upsert(&mut reminders, sample("a", 20)));
        assert_eq!(reminders.len(), 1);
        assert_eq!(reminders[0].due, 20);
        assert!(upsert(&mut reminders, sample("b", 30)));
        let chat = reminders[0].chat.clone();
        assert!(cancel(&mut reminders, &chat, "a"));
        assert_eq!(reminders.len(), 1);
        assert!(!cancel(&mut reminders, "missing", "a"));
    }

    #[test]
    fn the_list_stops_at_the_limit_and_a_due_one_leaves_once() {
        let mut reminders = Vec::new();
        for index in 0..LIMIT {
            assert!(upsert(&mut reminders, sample(&index.to_string(), 100)));
        }
        assert!(!upsert(&mut reminders, sample("overflow", 100)));
        assert!(upsert(&mut reminders, sample("0", 5)));
        let due = take_due(&mut reminders, 5);
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].message, "0");
        assert_eq!(reminders.len(), LIMIT - 1);
        assert!(take_due(&mut reminders, 5).is_empty());
        assert_eq!(next_due(&reminders), Some(100));
    }

    #[test]
    fn tomorrow_is_nine_the_next_local_morning() {
        let zone = TimeZone::get("America/New_York").unwrap();
        let now = Timestamp::from_second(1_704_067_200)
            .unwrap()
            .to_zoned(zone.clone());
        let due = When::Tomorrow.due(now.timestamp().as_second(), &zone);
        let morning = Timestamp::from_second(due).unwrap().to_zoned(zone);
        assert_eq!(morning.date(), now.date().tomorrow().unwrap());
        assert_eq!(morning.hour(), 9);
        assert_eq!(morning.minute(), 0);
    }

    #[test]
    fn detail_stays_hidden_behind_a_lock_or_the_content_switch() {
        assert!(shows_detail(false, true, false));
        assert!(!shows_detail(true, true, false));
        assert!(!shows_detail(false, false, false));
        assert!(!shows_detail(false, true, true));
    }
}
