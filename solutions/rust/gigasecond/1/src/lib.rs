use time::{Duration, PlainDateTime as DateTime, SignedDuration};

const DURATION: SignedDuration = Duration::seconds(1000_000_000);
// Returns a DateTime one billion seconds after start.
pub fn after(start: DateTime) -> DateTime {
    start.checked_add(DURATION).unwrap()
}
