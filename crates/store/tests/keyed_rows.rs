//! The keyed read's pages against Postgres, over rows the engine wrote (ADR 0004; founder-rulings.md#cell-and-scale, 2026-12-01:
//! "yes. put an agent on it. don't create chokepoints"). A wall holds units of one kind with an amount, a number and a text, some of
//! them lacking a fact, one changed after it was stated, one taken back. The units are started and changed by commands through the
//! engine's writer, the rows the pages read are read back through the engine's typed reads, and each page the store builds is run by
//! the engine (`Walls::keyed_step`). Each page is compared with an oracle computed in Rust from the current facts of the same
//! units: every filter, every order and direction, a cursor at every unit of the answer, and the pages of a walk from the first.

use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use engine::command::{Changing, FactAsk};
use engine::declaration::fact::StatedLimits;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use fixture::{AGENT, Lane, World, lane, ok, rows, run};
use record::fact::Stance;
use record::start::Start;
use std::collections::BTreeMap;
use std::io::Write as _;
use std::ops::Bound;
use store::keyed::page::{After, Direction, Filter, Page, Place, Reach, Scalar, Sort, Test};
use store::record::start::StartColumn;
use support::failure::Failure;

/// The facts a unit of the wall may hold.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum On {
    /// An amount.
    Price,
    /// A number.
    Size,
    /// A text.
    Label,
}

impl On {
    const fn fact_type(self) -> FactType {
        match self {
            Self::Price => FactType::Amount,
            Self::Size => FactType::Number,
            Self::Label => FactType::Text,
        }
    }
}

/// The attributes of the wall, one for each fact.
#[derive(Debug, Clone)]
struct Attributes {
    price: Uuid,
    size: Uuid,
    label: Uuid,
}

impl Attributes {
    const fn of(&self, on: &On) -> Uuid {
        match on {
            On::Price => self.price,
            On::Size => self.size,
            On::Label => self.label,
        }
    }

    /// The fact a current fact of `attribute` is, none for an attribute of no fact here.
    fn on(self, attribute: Uuid) -> Option<On> {
        if attribute == self.price {
            Some(On::Price)
        } else if attribute == self.size {
            Some(On::Size)
        } else if attribute == self.label {
            Some(On::Label)
        } else {
            None
        }
    }
}

/// A current value of a fact, in the order its type has.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Held {
    Whole(i64),
    Words(String),
}

impl Held {
    fn scalar(&self) -> Scalar {
        match self {
            Self::Whole(whole) => Scalar::Whole(*whole),
            Self::Words(words) => Scalar::Words(words.clone()),
        }
    }
}

/// A unit and the facts it holds now, read back from the database.
#[derive(Debug, Clone)]
struct Row {
    unit: Uuid,
    kind: String,
    held: BTreeMap<On, Held>,
}

/// What a case asks of a fact's value.
#[derive(Debug, Clone)]
enum Asks {
    Between(Bound<i64>, Bound<i64>),
    Words(&'static str),
}

/// One page's question: what is filtered, how it is ordered and which units it may list.
#[derive(Debug, Clone)]
struct Case {
    what: &'static str,
    filters: Vec<(On, Asks)>,
    order: Option<(On, Direction)>,
    /// The units, by their place in the order they were started, the grant reaches; every unit when none.
    reach: Option<Vec<usize>>,
}

const fn case(what: &'static str) -> Case {
    Case { what, filters: Vec::new(), order: None, reach: None }
}

impl Case {
    fn filter(mut self, on: On, asks: Asks) -> Self {
        self.filters.push((on, asks));
        self
    }

    const fn ordered(mut self, on: On, direction: Direction) -> Self {
        self.order = Some((on, direction));
        self
    }

    fn reaching(mut self, units: Vec<usize>) -> Self {
        self.reach = Some(units);
        self
    }
}

const fn whole(low: Bound<i64>, high: Bound<i64>) -> Asks {
    Asks::Between(low, high)
}

fn within(value: i64, low: Bound<i64>, high: Bound<i64>) -> bool {
    let above = match low {
        Bound::Included(least) => value >= least,
        Bound::Excluded(below) => value > below,
        Bound::Unbounded => true,
    };
    let below = match high {
        Bound::Included(most) => value <= most,
        Bound::Excluded(above) => value < above,
        Bound::Unbounded => true,
    };
    above && below
}

/// Whether the row holds what the case asks of every fact it filters: a unit that lacks the fact holds nothing.
fn passes(row: &Row, case: &Case) -> bool {
    case.filters.iter().all(|(on, asks)| match (row.held.get(on), asks) {
        (Some(Held::Whole(value)), Asks::Between(low, high)) => within(*value, *low, *high),
        (Some(Held::Words(value)), Asks::Words(wanted)) => value == wanted,
        (Some(Held::Whole(_)), Asks::Words(_)) | (Some(Held::Words(_)), Asks::Between(..)) | (None, Asks::Between(..) | Asks::Words(_)) => false,
    })
}

/// The units a case reaches, by the place they were started in.
fn reached(started: &[Uuid], case: &Case) -> Option<Vec<Uuid>> {
    case.reach.as_ref().map(|places| places.iter().filter_map(|place| started.get(*place).copied()).collect())
}

/// Whether a unit is one the case's reach lists.
fn reaches(reach: Option<&Vec<Uuid>>, unit: Uuid) -> bool {
    match reach {
        Some(units) => units.contains(&unit),
        None => true,
    }
}

/// The units the case lists, in the order the case puts them: by the ordered fact and then the unit, the units that lack it after
/// them by their id; by their id when nothing is ordered.
fn oracle(rows: &[Row], started: &[Uuid], case: &Case) -> Vec<Uuid> {
    let reach = reached(started, case);
    let mut listed: Vec<&Row> = rows.iter().filter(|row| row.kind == AGENT && passes(row, case) && reaches(reach.as_ref(), row.unit)).collect();
    let Some((on, direction)) = case.order.clone() else {
        listed.sort_by(|a, b| a.unit.as_bytes().cmp(b.unit.as_bytes()));
        return listed.into_iter().map(|row| row.unit).collect();
    };
    let (mut held, mut lacking): (Vec<&Row>, Vec<&Row>) = listed.into_iter().partition(|row| row.held.contains_key(&on));
    held.sort_by(|a, b| (a.held.get(&on), a.unit.as_bytes()).cmp(&(b.held.get(&on), b.unit.as_bytes())));
    if direction == Direction::Falling {
        held.reverse();
    }
    lacking.sort_by(|a, b| a.unit.as_bytes().cmp(b.unit.as_bytes()));
    held.into_iter().chain(lacking).map(|row| row.unit).collect()
}

/// Where a cursor on `row` stands in the order of `case`.
fn standing(case: &Case, row: &Row) -> Place {
    match case.order.clone() {
        Some((on, _direction)) => match row.held.get(&on) {
            Some(held) => Place::Held(held.scalar()),
            None => Place::Lacking,
        },
        None => Place::Lacking,
    }
}

fn page_of(wall: Uuid, attributes: &Attributes, started: &[Uuid], case: &Case, size: u64, after: Option<&Row>) -> Result<Page, Failure> {
    let mut page = Page::of(wall, AGENT, size).map_err(|unkeyed| Failure::missing("page", &unkeyed))?;
    for (on, asks) in &case.filters {
        let test = match asks {
            Asks::Between(low, high) => Test::Whole { low: *low, high: *high },
            Asks::Words(words) => Test::Words(String::from(*words)),
        };
        page = page.filtered(Filter::of(attributes.of(on), test));
    }
    if let Some((on, direction)) = case.order.clone() {
        page = page.sorted(Sort::of(attributes.of(&on), &on.fact_type(), direction).map_err(|unkeyed| Failure::missing("order", &unkeyed))?);
    }
    if let Some(units) = reached(started, case) {
        page = page.within(Reach::Units(units));
    }
    if let Some(row) = after {
        page = page.after(After::at(standing(case, row), row.unit));
    }
    Ok(page)
}

/// The units of a page, the steps run in order, each asking for the rows the page still wants.
async fn run_page(walls: &Walls, writer: &Writer, page: &Page) -> Result<Vec<Uuid>, Failure> {
    let mut got: Vec<Uuid> = Vec::new();
    for step in page.steps().map_err(|unkeyed| Failure::missing("steps of the page", &unkeyed))? {
        let have = u64::try_from(got.len())?;
        let wanted = page.size().checked_sub(have).ok_or_else(|| Failure::unequal("the most rows of the page", &page.size(), &have))?;
        if wanted == 0 {
            break;
        }
        let read = walls.keyed_step(writer, page, &step, wanted).await?;
        got.extend(read.iter().map(Start::unit));
    }
    Ok(got)
}

fn amount(minor: i64) -> Result<FactValue, base::refusal::Refusal> {
    FactValue::amount(minor)
}

/// The units the wall holds and the facts each holds now, read back through the engine.
async fn read_rows(walls: &Walls, writer: &Writer, attributes: &Attributes) -> Result<Vec<Row>, Failure> {
    let starts: Vec<Start<base::mark::Read>> = rows(walls, writer, StartColumn::Table).await?;
    let mut read = Vec::new();
    for start in &starts {
        let mut held = BTreeMap::new();
        for fact in walls.current_facts(writer, start.unit()).await? {
            if fact.stance() != Stance::Assert {
                continue;
            }
            let Some(on) = attributes.clone().on(fact.attribute()) else { continue };
            let value = match on {
                On::Price | On::Size => {
                    let bytes: [u8; 8] = fact.value().encode().as_slice().try_into()?;
                    Held::Whole(i64::from_be_bytes(bytes))
                }
                On::Label => Held::Words(String::from(fact.value().text_or(()).map_err(|()| Failure::missing("text of the label", &fact.value()))?)),
            };
            let _first = held.insert(on, value);
        }
        read.push(Row { unit: start.unit(), kind: String::from(start.under().name()), held });
    }
    Ok(read)
}

/// What a unit holds when it is started: its price, its size and its label, each when it has one.
#[derive(Debug, Clone)]
struct Plan {
    price: Option<i64>,
    size: Option<i64>,
    label: Option<&'static str>,
}

const fn plan(price: Option<i64>, size: Option<i64>, label: Option<&'static str>) -> Plan {
    Plan { price, size, label }
}

fn plans() -> Vec<Plan> {
    vec![
        plan(Some(-i64::MAX), Some(-2), Some("a")),
        plan(Some(-500), Some(0), Some("b")),
        plan(Some(-500), Some(3), Some("a")),
        plan(Some(-5), None, Some("a")),
        plan(Some(-1), Some(1), Some("ab")),
        plan(Some(0), Some(-1), Some("b")),
        plan(Some(0), Some(2), Some("a")),
        plan(Some(7), Some(2), None),
        plan(Some(300), Some(-2), Some("a")),
        plan(Some(i64::MAX), Some(3), Some("b")),
        plan(None, Some(1), Some("a")),
        plan(None, None, Some("b")),
        // Stated 40 and then changed to -40.
        plan(Some(40), Some(0), Some("a")),
        // Stated 5 and then taken back.
        plan(Some(5), Some(1), Some("b")),
    ]
}

/// The unit started at `place`.
fn unit_at(started: &[Uuid], place: usize) -> Result<Uuid, Failure> {
    started.get(place).copied().ok_or_else(|| Failure::missing("unit at this place", &(place, started)))
}

async fn scene() -> Result<(Lane, Writer, Attributes, Vec<Uuid>), Failure> {
    let attributes = Attributes { price: id::issue(), size: id::issue(), label: id::issue() };
    let mut world = World::entity_agent().describes(vec![
        (attributes.price, StatedLimits::amount(-i64::MAX, i64::MAX)),
        (attributes.size, StatedLimits::number(-1000, 1000)),
        (attributes.label, World::any_text()),
    ]);
    let lane = lane().await?;
    let writer = lane.found(&mut world, Clock::System).await?;
    let mut command = world.command("starts the units", Vec::new())?;
    let mut started = Vec::new();
    for each in plans() {
        let mut start = world.agent_start()?.stating(world.active()?);
        if let Some(minor) = each.price {
            start = start.stating(FactAsk::new(attributes.price, amount(minor)?, Stance::Assert));
        }
        if let Some(number) = each.size {
            start = start.stating(FactAsk::new(attributes.size, FactValue::number(number), Stance::Assert));
        }
        if let Some(words) = each.label {
            start = start.stating(FactAsk::new(attributes.label, FactValue::text(words)?, Stance::Assert));
        }
        started.push(start.unit());
        command = command.starting(start);
    }
    ok(writer.apply(command).await, "the units are started")?;
    let changed = Changing::new(unit_at(&started, 12)?).stating(FactAsk::new(attributes.price, amount(-40)?, Stance::Assert));
    ok(writer.apply(world.command("changes a price", Vec::new())?.changing(changed)).await, "a price is changed")?;
    let taken_back = Changing::new(unit_at(&started, 13)?).stating(FactAsk::new(attributes.price, amount(5)?, Stance::Retract));
    ok(writer.apply(world.command("takes a price back", Vec::new())?.changing(taken_back)).await, "a price is taken back")?;
    Ok((lane, writer, attributes, started))
}

fn cases() -> Vec<Case> {
    use Bound::{Excluded, Included, Unbounded};
    use Direction::{Falling, Rising};
    vec![
        case("no order, no filter"),
        case("price rising").ordered(On::Price, Rising),
        case("price falling").ordered(On::Price, Falling),
        case("price rising from -5, across the segments").ordered(On::Price, Rising).filter(On::Price, whole(Included(-5), Unbounded)),
        case("price falling above -500 up to 7").ordered(On::Price, Falling).filter(On::Price, whole(Excluded(-500), Included(7))),
        case("price rising from -1 to 0, either side of the boundary").ordered(On::Price, Rising).filter(On::Price, whole(Included(-1), Included(0))),
        case("price falling below zero").ordered(On::Price, Falling).filter(On::Price, whole(Unbounded, Excluded(0))),
        case("price rising from zero").ordered(On::Price, Rising).filter(On::Price, whole(Included(0), Unbounded)),
        case("price rising equal to zero").ordered(On::Price, Rising).filter(On::Price, whole(Included(0), Included(0))),
        case("price falling equal to -500").ordered(On::Price, Falling).filter(On::Price, whole(Included(-500), Included(-500))),
        case("price rising above the greatest amount").ordered(On::Price, Rising).filter(On::Price, whole(Excluded(i64::MAX), Unbounded)),
        case("price rising with a size from -2 to 0").ordered(On::Price, Rising).filter(On::Size, whole(Included(-2), Included(0))),
        case("price falling with a size from 1").ordered(On::Price, Falling).filter(On::Size, whole(Included(1), Unbounded)),
        case("price rising with the label a").ordered(On::Price, Rising).filter(On::Label, Asks::Words("a")),
        case("price rising with the label a and a size below 1").ordered(On::Price, Rising).filter(On::Label, Asks::Words("a")).filter(On::Size, whole(Unbounded, Excluded(1))),
        case("size rising").ordered(On::Size, Rising),
        case("size falling with a price from zero").ordered(On::Size, Falling).filter(On::Price, whole(Included(0), Unbounded)),
        case("label rising").ordered(On::Label, Rising),
        case("label falling").ordered(On::Label, Falling),
        case("no order, a price below zero").filter(On::Price, whole(Unbounded, Excluded(0))),
        case("no order, the label a and a size from 0").filter(On::Label, Asks::Words("a")).filter(On::Size, whole(Included(0), Unbounded)),
        case("price rising, the units 0 3 5 10 and 12 reached").ordered(On::Price, Rising).reaching(vec![0, 3, 5, 10, 12]),
        case("price falling from -5, the units 1 2 4 6 9 and 13 reached").ordered(On::Price, Falling).filter(On::Price, whole(Included(-5), Unbounded)).reaching(vec![1, 2, 4, 6, 9, 13]),
        case("no order, the units 11 and 2 reached").reaching(vec![11, 2]),
    ]
}

/// One case against the database: every walk of its pages compared with the oracle. The number of pages read.
async fn judged(walls: &Walls, writer: &Writer, attributes: &Attributes, started: &[Uuid], every: &[Row], case: &Case) -> Result<usize, Failure> {
    let expected = oracle(every, started, case);
    let by_unit: BTreeMap<Uuid, &Row> = every.iter().map(|row| (row.unit, row)).collect();
    let row_of = |unit: Uuid| by_unit.get(&unit).copied().ok_or_else(|| Failure::missing("row of this unit", &unit).within(case.what));
    let wall = writer.wall();
    let mut pages = 0_usize;
    // The walk: each page after the last unit of the page before.
    let mut after: Option<&Row> = None;
    for chunk in expected.chunks(4) {
        let got = run_page(walls, writer, &page_of(wall, attributes, started, case,4, after)?).await?;
        if got != chunk {
            return Err(Failure::unequal("the units of the walk after this one", chunk, &got).within(&after.map(|row| row.unit)).within(case.what));
        }
        pages = pages.checked_add(1).ok_or_else(|| Failure::overflow("the count of pages"))?;
        if let Some(unit) = chunk.last() {
            after = Some(row_of(*unit)?);
        }
    }
    let last = run_page(walls, writer, &page_of(wall, attributes, started, case,4, after)?).await?;
    if !last.is_empty() {
        return Err(Failure::unequal("the units of the page after the last", &Vec::<Uuid>::new(), &last).within(case.what));
    }
    // A cursor at every unit of the answer.
    for (place, unit) in expected.iter().enumerate() {
        let from = place.checked_add(1).ok_or_else(|| Failure::overflow("the place of a unit"))?;
        let rest = expected.get(from..).ok_or_else(|| Failure::missing("units from this place", &(from, &expected)).within(case.what))?;
        let want: Vec<Uuid> = rest.iter().take(3).copied().collect();
        let got = run_page(walls, writer, &page_of(wall, attributes, started, case,3, Some(row_of(*unit)?))?).await?;
        if got != want {
            return Err(Failure::unequal("the three units after this one", &want, &got).within(&(place, unit)).within(case.what));
        }
        pages = pages.checked_add(1).ok_or_else(|| Failure::overflow("the count of pages"))?;
    }
    // A page of one row, the first.
    let first = run_page(walls, writer, &page_of(wall, attributes, started, case,1, None)?).await?;
    let want: Vec<Uuid> = expected.iter().take(1).copied().collect();
    if first != want {
        return Err(Failure::unequal("the first row", &want, &first).within(case.what));
    }
    Ok(pages)
}

#[test]
fn correct_every_page_of_the_engines_rows_is_the_oracles() -> Result<(), Failure> {
    run(async {
        let (lane, writer, attributes, started) = scene().await?;
        let every = read_rows(&lane.walls, &writer, &attributes).await?;
        let want = plans().len().checked_add(1).ok_or_else(|| Failure::overflow("the count of units"))?;
        if every.len() != want {
            return Err(Failure::unequal("the count of the wall's units, those started and the founding agent", &want, &every.len()));
        }
        let mut pages = 0_usize;
        for each in cases() {
            let read = judged(&lane.walls, &writer, &attributes, &started, &every, &each).await?;
            pages = pages.checked_add(read).ok_or_else(|| Failure::overflow("the count of pages"))?;
        }
        writeln!(std::io::stdout().lock(), "keyed_rows: {} cases, {pages} pages read, each the oracle's", cases().len())?;
        Ok(())
    })
}

/// A price changed after it was stated is read by its current value, and a price taken back leaves its unit among the lacking:
/// the rows the oracle reads say so, and the page is the oracle's.
#[test]
fn correct_a_changed_price_is_ordered_by_its_current_value_and_a_price_taken_back_lacks() -> Result<(), Failure> {
    run(async {
        let (lane, writer, attributes, started) = scene().await?;
        let every = read_rows(&lane.walls, &writer, &attributes).await?;
        let by_unit: BTreeMap<Uuid, &Row> = every.iter().map(|row| (row.unit, row)).collect();
        let price_of = |place: usize| -> Result<Option<Held>, Failure> {
            let unit = unit_at(&started, place)?;
            Ok(by_unit.get(&unit).ok_or_else(|| Failure::missing("row of this unit", &unit))?.held.get(&On::Price).cloned())
        };
        if price_of(12)? != Some(Held::Whole(-40)) {
            return Err(Failure::unequal("the changed price", &Some(Held::Whole(-40)), &price_of(12)?));
        }
        if price_of(13)?.is_some() {
            return Err(Failure::unequal("the price taken back", &None::<Held>, &price_of(13)?));
        }
        let rising = case("price rising").ordered(On::Price, Direction::Rising);
        let listed = run_page(&lane.walls, &writer, &page_of(writer.wall(), &attributes, &started, &rising, 100, None)?).await?;
        let places: BTreeMap<Uuid, usize> = listed.iter().copied().enumerate().map(|(place, unit)| (unit, place)).collect();
        let place_of = |at: usize| -> Result<usize, Failure> {
            let unit = unit_at(&started, at)?;
            places.get(&unit).copied().ok_or_else(|| Failure::missing("place of this unit", &unit))
        };
        let held = every.iter().filter(|row| row.held.contains_key(&On::Price)).count();
        let (least, changed, taken_back) = (place_of(0)?, place_of(12)?, place_of(13)?);
        if !(least < changed && changed < held && taken_back >= held) {
            return Err(Failure::unequal("the places", "the least, the changed, then past the units that hold a price the one taken back", &(least, changed, held, taken_back)));
        }
        Ok(())
    })
}
