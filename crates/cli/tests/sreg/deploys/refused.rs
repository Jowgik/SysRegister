//! A deploy's answer is told by its body, never by its status: the front answers a refused step under its code's own class status
//! (`serve::deploy`, the deploy route), and a refusal of the request itself is the body with a `code` at its top.

use super::{BREAKS, Placed, notes};
use crate::scripted::{Says, Scripted, User};
use base::id;
use serde_json::json;
use support::failure::{Failure, same};

/// A status of each class a step's code or a request's refusal is answered under.
const STATUSES: [u16; 5] = [400, 403, 404, 409, 500];

/// Under every status a refused step ends the deploy as the deploy's own refusal (JG1611), with its code, its words and its unit.
#[test]
fn correct_a_step_refused_under_any_status_is_the_deploys_answer() -> Result<(), Failure> {
    for status in STATUSES {
        let (user, placed, unit) = (User::new()?, Placed::new(), id::issue());
        let front = Scripted::of(vec![Says::whole(200, placed.place(placed.secret.key(), true)), Says::whole(status, placed.deployed(Some(unit)))])?;
        let ran = user.runs(&["deploy", &notes(&user)?, "--front", &front.url()], &[("SREG_SECRET_KEY", placed.secret.shown().as_str())], "")?;
        let message = ran.failed("JG1611").map_err(|why| why.within(&status))?;
        for told in [BREAKS, "A unit breaks the version.", "Change the unit.", &unit.to_string()] {
            if !message.contains(told) {
                return Err(Failure::missing("part of the refusal", &message).within(told).within(&status));
            }
        }
        same("the requests of a refused deploy", &front.heard()?.len(), &2)?;
    }
    Ok(())
}

/// Under every status a body with a code at its top is the front's refusal of the request, told as the front wrote it.
#[test]
fn correct_a_code_at_the_top_is_the_fronts_refusal_under_any_status() -> Result<(), Failure> {
    for status in STATUSES {
        let (user, placed) = (User::new()?, Placed::new());
        let refusal = json!({"code": BREAKS, "says": "The front refuses.", "next": "Ask again."});
        let front = Scripted::of(vec![Says::whole(200, placed.place(placed.secret.key(), true)), Says::whole(status, refusal)])?;
        let ran = user.runs(&["deploy", &notes(&user)?, "--front", &front.url()], &[("SREG_SECRET_KEY", placed.secret.shown().as_str())], "")?;
        let message = ran.failed("JG1609").map_err(|why| why.within(&status))?;
        if !message.contains("The front refuses.") {
            return Err(Failure::missing("the front's words", &message).within(&status));
        }
        same("the requests of a refused deploy", &front.heard()?.len(), &2)?;
    }
    Ok(())
}
