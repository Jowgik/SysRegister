//! Every caller of a repeated command is answered with the recorded outcome on each pool a front opens (docs/design.md section 11: "Writer
//! dies mid-batch: callers retry by key"). The front holds `FRONT_SANDBOX_POOL` connections to its sandbox database and
//! `FRONT_LIVE_POOL` to its live one: twenty callers at once each send one signed command several times to a wall opened on a pool of that
//! size, and every answer is the one applied transaction. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use engine::command::Starting;
use engine::keys::{KeyService, KeyStore};
use engine::walls::{Anchor, Walls};
use std::collections::BTreeSet;
use std::sync::Arc;
use support::database::Database;
use support::failure::Failure;
use test_units::wall::{Wall, active, applied_act};
use tokio::sync::Barrier;

/// The callers at once, and how many times each sends the command before it reads its answers.
const CALLERS: usize = 20;
const SENDS: usize = 10;

/// The command sent by every caller to a wall whose engine holds `connections` connections: each answer is the one applied transaction.
/// A lost answer is shown with how the wall's writer ended.
fn answered_on(connections: u32) -> Result<(), Failure> {
    support::project::run(async {
        let (record, keys) = (Database::create("sandbox")?, Database::create("keys")?);
        let store = KeyStore::connect(keys.url(), 2).await?;
        store.migrate().await?;
        let service: Arc<dyn KeyService> = Arc::new(store);
        let key = support::project::sealer().key();
        let walls = Walls::connect(record.url(), connections, service, Anchor::new(Arc::new(sealer::store::MemoryHeads::signed_by(key)), key)).await?;
        walls.migrate().await?;
        let wall = Wall::found(&walls).await?;
        let command = wall.command("a start asked by twenty callers")?.starting(Starting::of_version(&wall.agent_kind()?)?.stating(active()?));
        let barrier = Arc::new(Barrier::new(CALLERS));
        let mut callers = Vec::with_capacity(CALLERS);
        for _caller in 0..CALLERS {
            let (writer, barrier, command) = (wall.writer().clone(), Arc::clone(&barrier), command.clone());
            callers.push(tokio::spawn(async move {
                let _released = barrier.wait().await;
                let mut sent = Vec::with_capacity(SENDS);
                for _send in 0..SENDS {
                    sent.push(writer.submit(command.clone()).await);
                }
                let mut answers = Vec::with_capacity(SENDS);
                for each in sent {
                    answers.push(match each {
                        Ok(heard) => heard.await.map_err(|lost| Failure::missing("answer", &lost)).and_then(|answer| applied_act(answer, "one answer")),
                        Err(refused) => applied_act(Err(refused), "one send"),
                    });
                }
                answers
            }));
        }
        let mut transactions = BTreeSet::new();
        let mut unanswered = Vec::new();
        for caller in callers {
            for answer in caller.await.map_err(|panicked| Failure::missing("end of a caller's task", &panicked))? {
                match answer {
                    Ok(transaction) => {
                        let _seen = transactions.insert(transaction);
                    }
                    Err(failure) => unanswered.push(failure),
                }
            }
        }
        let ended = wall.writer().close().await;
        if unanswered.is_empty() && transactions.len() == 1 {
            Ok(())
        } else {
            Err(Failure::unequal("the transactions, the count of sends with no applied answer, the first of them and the end of the writer", &(1_usize, 0_usize), &(transactions.len(), unanswered.len(), unanswered.first(), ended)))
        }
    })
}

#[test]
fn concurrent_every_caller_of_one_command_is_answered_on_the_sandbox_pool() -> Result<(), Failure> {
    answered_on(serve::FRONT_SANDBOX_POOL)
}

#[test]
fn concurrent_every_caller_of_one_command_is_answered_on_the_live_pool() -> Result<(), Failure> {
    answered_on(serve::FRONT_LIVE_POOL)
}
