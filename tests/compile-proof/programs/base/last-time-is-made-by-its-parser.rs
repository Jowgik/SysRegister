// expect: E0603 tuple variant `Was` is private
// Adversarial (2026-11-14): a wall's last time is a time its parser made: no time before 1970 stands as the last one.
pub fn wrong() -> base::time::Last { base::time::Last::Was(-1) }
