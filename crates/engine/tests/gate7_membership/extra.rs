//! New checks of the finishing lane (each a new name; no committed check is changed): the corrected versions of the four checks
//! known to be defective (item 4 concurrent and load, item 5 atomic and enforced), the control the item 5 privacy check lacks, and
//! compile proof that reads the error a program draws by its text where this rustc prints no code. Each states its bar first.

use crate::checks::{imaged, node_rows_equal, one_wins, together};
use crate::common::{Lane, World, lane, run};
use crate::fixture::{Attrs, GROUP, Scene, open_kind, rules_kind};
use crate::item1::refused_with;
use base::fact::FactValue;
use engine::command::Starting;
use engine::kind_rules::refusal::Rule;
use node::link::Beginning;
use record::fact::Stance;
use std::path::{Path, PathBuf};
use std::time::Instant;
use support::failure::Failure;
use unit::membership::{Count, Direction, Membership};
use unit::records::Sensitivity;
use unit::shelf::Shelf;

async fn rules_scene(lane: &Lane, mark: Sensitivity) -> Result<Scene, Failure> {
    let world = World::generic();
    let attrs = Attrs::of(&world);
    Box::pin(Scene::open(lane, world, attrs.clone(), &[rules_kind(&attrs, mark)?], 1)).await
}

async fn node_of(scene: &Scene, limit: i64, weights: &[i64]) -> Result<(Beginning, Vec<Starting>), Failure> {
    let mut held = Vec::new();
    for weight in weights {
        held.push(scene.started("a", *weight).await?);
    }
    let refs: Vec<&Starting> = held.iter().collect();
    let (begin, node) = scene.begins(1, "open", &refs, Some(limit), None)?;
    scene.applies(begin, "a node begins").await?;
    Ok((node, held))
}

/// Item 4, concurrent, corrected: the committed check declares version 1 again (the scene's project holds it already). Here the
/// project holds version 1 and two writers declare each next version at once.
#[test]
fn concurrent_two_declarations_of_each_next_version_after_the_first_give_one_winner_in_twenty_rounds() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let world = World::generic();
        let attrs = Attrs::of(&world);
        let scene = Box::pin(Scene::open(&lane, world, attrs.clone(), &[open_kind(&attrs, false, false)?], 1)).await?;
        let body = open_kind(&scene.attrs, false, false)?;
        let mut shelf = Shelf::<Membership>::of(scene.project);
        let mut versions = Vec::new();
        for _each in 0_i32..21_i32 {
            let (next, version) = shelf.declared(GROUP, body.clone())?;
            shelf = next;
            versions.push(version);
        }
        let (_first, rest) = versions.split_first().ok_or_else(|| Failure::missing("first version", &versions))?;
        for (round, version) in rest.iter().enumerate() {
            let (one, two) = (scene.project_carries(&scene.declared(version)?)?, scene.project_carries(&scene.declared(version)?)?);
            let got = together(&scene.project_writer, one, two).await?;
            one_wins(&got, "JG1254").map_err(|failure| failure.within(&round))?;
        }
        Ok(())
    })
}

/// Item 4, load, corrected: the committed check names its kind by the nil id, which is not a version 7 id; here the attribute is one.
#[test]
fn load_a_kind_of_many_states_with_a_version_seven_attribute_is_declared_and_read_back_as_the_states_grow() -> Result<(), Failure> {
    let mut figures = Vec::new();
    for size in [5_usize, 10, 20, 40] {
        let names: Vec<String> = (0..size).map(|each| format!("s{each}")).collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let attribute = base::id::issue();
        let begun = Instant::now();
        let mut stating = Membership::stating(attribute, Sensitivity::NotSensitive, unit::access::Access::Open, &refs, &refs, Direction::Flat)?;
        for node in &refs {
            for member in &refs {
                stating = stating.rule(node, member, Count::at_least(1), Count::any())?;
            }
        }
        let kind = stating.declared()?;
        let (_shelf, version) = Shelf::<Membership>::of(base::id::issue()).declared(GROUP, kind)?;
        let read = crate::fixture::stored_membership(2, GROUP, 1, &version.encoded())?;
        figures.push((size.checked_mul(size).ok_or_else(|| Failure::overflow("the count of state pairs"))?, begun.elapsed().as_micros(), read.version()));
    }
    support::say!("load figures, a kind of N state pairs declared, encoded and read back (pairs, microseconds, version): {figures:?}");
    Ok(())
}

/// Item 5, atomic, corrected: the committed check puts a node fact and a join in one act, which the engine refuses as no single
/// operation (`OperationNotOne`), so it never reaches the rule. Here one act holds two joins, the first inside the limit and the
/// second over it: the act is refused by the rule and writes neither.
#[test]
fn atomic_an_act_with_a_join_inside_the_limit_and_a_join_over_it_writes_neither() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let scene = rules_scene(&lane, Sensitivity::NotSensitive).await?;
        let (node, _held) = node_of(&scene, 5, &[2]).await?;
        let (light, heavy) = (scene.started("a", 1).await?, scene.started("a", 9).await?);
        let before = imaged(&lane, &scene).await?;
        let command = scene.world.command("joins two members", Vec::new())?.joining(&light, &node).joining(&heavy, &node);
        scene.refuses(command, Rule::Unit(unit::refusal::Refusal::Operator(operators::refusal::Refusal::MustBeLessOrEqual)), "two joins in one act, the second over the limit").await?;
        let after = imaged(&lane, &scene).await?;
        node_rows_equal(&before, &after)?;
        scene.applies(scene.joins(&light, &node)?, "the join inside the limit applies alone").await
    })
}

/// Item 5, enforced, corrected: the committed check expects JG1024 from another wall's act and the engine gives JG1023, the code
/// item 1 and item 2 expect for the same case (a node that wall has not begun).
#[test]
fn enforced_a_rule_is_refused_on_every_path_and_another_walls_act_on_the_node_is_refused_jg1023() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (one, two) = (rules_scene(&lane, Sensitivity::NotSensitive).await?, rules_scene(&lane, Sensitivity::NotSensitive).await?);
        let heavy = one.started("a", 9).await?;
        let (by_begin, _node) = one.begins(1, "open", &[&heavy], Some(5), None)?;
        refused_with(&one, by_begin, "JG1303", "by a node begun over its limit").await?;
        let (node, _held) = node_of(&one, 5, &[2]).await?;
        refused_with(&one, one.joins(&heavy, &node)?, "JG1303", "by a join").await?;
        refused_with(&one, one.states(&node, one.attrs.limit, FactValue::number(1), Stance::Assert)?, "JG1303", "by a node fact").await?;
        refused_with(&two, two.joins(&heavy, &node)?, "JG1023", "another wall's act names the node and the member").await
    })
}

/// Item 5, private, with its control: the committed check looks for the number's raw bytes in a row printed as `Number(4242)`, so it
/// passes whether or not the value is stored plain. The same limit is stated under a kind that does not mark it sensitive: its
/// printed value must be found in `node_facts` (the check sees it), and under the sensitive kind it must not.
#[test]
fn private_a_sensitive_limit_is_absent_from_node_facts_and_the_unmarked_control_is_seen() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let plain = "Number(4242)";
        let mut seen = Vec::new();
        for mark in [Sensitivity::NotSensitive, Sensitivity::Sensitive] {
            let scene = rules_scene(&lane, mark).await?;
            let (node, _held) = node_of(&scene, 4242, &[2]).await?;
            let image = imaged(&lane, &scene).await?;
            seen.push(image.node_facts.iter().any(|row| row.contains(&node.id().to_string()) && row.contains(plain)));
        }
        match seen.as_slice() {
            [true, false] => Ok(()),
            // The control is not seen, so this check cannot see plaintext.
            [false, _] => Err(Failure::missing("unmarked limit, the control, in node_facts", &seen)),
            other => Err(Failure::unequal("whether node_facts holds the plaintext of the unmarked limit, and of the sensitive one", &[true, false], other)),
        }
    })
}

/// Bar 11, compile proof of the items: every program of programs/, each compiled alone against the libraries of this target by the
/// one driver (`compile_proof::alone`), draws what its first line names: its code, or for an error rustc gives no code (a struct
/// literal over private fields in rustc 1.99), its message.
#[test]
fn compile_proof_each_own_program_is_compiled_alone_and_draws_its_code_or_its_message() -> Result<(), Failure> {
    let own = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("gate7_membership").join("programs");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("gate7-membership-extra");
    let mut programs: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(&own).map_err(|why| Failure::file(&own, why))? {
        let path = entry.map_err(|why| Failure::file(&own, why))?.path();
        if path.extension().and_then(|extension| extension.to_str()) == Some("rs") {
            programs.push(path);
        }
    }
    programs.sort();
    let mut wrong = Vec::new();
    for program in &programs {
        match compile_proof::alone::check(program, &["unit", "operators", "base"], &out) {
            Ok(said) => support::say!("held   {said}"),
            Err(said) => {
                support::say!("BROKEN {said}");
                wrong.push(said);
            }
        }
    }
    support::say!("compile proof of the items by message: {} programs", programs.len());
    if wrong.is_empty() { Ok(()) } else { Err(Failure::standing("programs that did not do what their first line says", &wrong)) }
}
