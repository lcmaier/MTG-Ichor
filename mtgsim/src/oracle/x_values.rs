//! CR 107.3a and 601.2b: the values of X a caster may announce, and why
//! (`mana-architecture.md` §3.7).
//!
//! Asked at 601.2b, once the alternative and additional costs are announced.
//! The legal values run from the least to the most, and the most is read in
//! closed form, never searched: X adds only generic mana and no cost change
//! reads it, so CR 601.2f's total is the same pips beside a generic part
//! linear in X (`ManaComponent`), and the inventory says once how much
//! generic mana it can pay alongside those pips
//! ([`ManaSupply::max_generic_payable_alongside`]). Rules that cut a gap, a
//! loyalty ability's −X or a target with mana value X, arrive with their
//! surfaces and offer the set form, [`OfferedNumbers::Set`].

use std::num::NonZeroU64;

use crate::engine::cost_determination::TotalCostInX;
use crate::oracle::mana_supply::{ManaSupply, NonManaCosts};
use crate::state::game_state::GameState;
use crate::types::costs::Cost;
use crate::types::ids::{ObjectId, PlayerId};
use crate::types::mana::{ManaCost, ManaSymbol};

/// The values of X a caster may announce for a spell, and the facts the why
/// panel says they stop at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalXValues {
    pub offered: OfferedNumbers,
    /// The card says "X can't be 0", which is why the least is 1.
    pub x_cant_be_zero: bool,
    /// Why a larger X is not offered; `None` when the cost being paid has no
    /// X, so X is 0 (CR 601.2b announces "a variable cost that will be
    /// paid", and 107.3b says the same of an effect's free cast).
    pub bound: Option<XStop>,
}

/// What stops a larger X: the mana the caster can pay, or, for "choose X"
/// whose modes are each chosen once, the modes there are to choose, when
/// those run out first (CR 700.2d).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XStop {
    Mana(XBound),
    /// The most modes the count can take: an X past it lists no set.
    Modes(u64),
}

impl LegalXValues {
    /// Every X from 0 through `at_most`: what a one-X cost with no other
    /// generic mana offers when `at_most` generic mana is payable beside its
    /// pips. A provider asked outside a cast, a test's, is handed it.
    pub fn zero_through(at_most: u64) -> LegalXValues {
        LegalXValues {
            offered: OfferedNumbers::Interval { at_least: 0, at_most },
            x_cant_be_zero: false,
            bound: Some(XStop::Mana(XBound {
                pips: ManaCost::zero(),
                max_generic_payable: at_most,
                generic_besides_x: 0,
                x_symbol_count: 1,
            })),
        }
    }

    /// These values, none past `most` modes: "choose X" whose modes are each
    /// chosen once lists no set for a larger X (CR 700.2d). `None` when no
    /// value is left, which reverses the cast as an unpayable X does.
    pub fn capped_at_modes(self, most: u64) -> Option<LegalXValues> {
        if most >= self.offered.at_most() {
            return Some(self);
        }
        let offered = match self.offered {
            OfferedNumbers::Interval { at_least, .. } | OfferedNumbers::NoTop { at_least } if at_least <= most => OfferedNumbers::Interval { at_least, at_most: most },
            OfferedNumbers::Interval { .. } | OfferedNumbers::NoTop { .. } => return None,
            OfferedNumbers::Set(values) => {
                let kept: Vec<u64> = values.into_iter().filter(|&x| x <= most).collect();
                if kept.is_empty() {
                    return None;
                }
                OfferedNumbers::Set(kept)
            }
        };
        Some(LegalXValues { offered, bound: Some(XStop::Modes(most)), ..self })
    }
}

/// The numbers a question that asks for one offers: the values of X at
/// `Question::ChooseXValue`, the amounts at `Question::ChooseAmountOfManaToPay`,
/// and the numbers of a "choose a number" at `Question::ChooseNumber`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfferedNumbers {
    /// Every number from `at_least` through `at_most`.
    Interval { at_least: u64, at_most: u64 },
    /// These, ascending, when a rule cuts a gap: Tamiyo, Compleated Sage's −X
    /// over cards of mana value 0, 1, 4, 6 and 7 offers those.
    Set(Vec<u64>),
    /// Every number from `at_least` up: "choose a number" with no most
    /// printed (Void, Choice of Damnations), which CR 107.1b bounds below
    /// and nothing bounds above. No X is offered this way: an X is bounded
    /// by what can be paid.
    NoTop { at_least: u64 },
}

impl OfferedNumbers {
    /// Whether exactly one value is offered: then it is announced without
    /// asking (`backlog.md` §2.22's rule 1).
    pub fn has_one_value(&self) -> bool {
        match self {
            OfferedNumbers::Interval { at_least, at_most } => at_least == at_most,
            OfferedNumbers::Set(values) => values.len() == 1,
            OfferedNumbers::NoTop { .. } => false,
        }
    }

    /// The least value offered.
    pub fn at_least(&self) -> u64 {
        match self {
            OfferedNumbers::Interval { at_least, .. } | OfferedNumbers::NoTop { at_least } => *at_least,
            OfferedNumbers::Set(values) => values.first().copied().unwrap_or(0),
        }
    }

    /// The values offered that are less than `limit`, all of them with no
    /// limit: a retry's offer, below the amount that could not be paid. A
    /// payment's interval starts at 0, so a retry is always left one value.
    pub fn less_than(self, limit: Option<u64>) -> OfferedNumbers {
        let Some(limit) = limit else { return self };
        match self {
            OfferedNumbers::Interval { at_least, at_most } => {
                OfferedNumbers::Interval { at_least, at_most: at_most.min(limit.saturating_sub(1)).max(at_least) }
            }
            OfferedNumbers::Set(values) => OfferedNumbers::Set(values.into_iter().filter(|value| *value < limit).collect()),
            OfferedNumbers::NoTop { at_least } => OfferedNumbers::Interval { at_least, at_most: limit.saturating_sub(1).max(at_least) },
        }
    }

    /// The most value offered, the largest number there is where no most is
    /// printed.
    pub fn at_most(&self) -> u64 {
        match self {
            OfferedNumbers::Interval { at_most, .. } => *at_most,
            OfferedNumbers::Set(values) => values.last().copied().unwrap_or(0),
            OfferedNumbers::NoTop { .. } => u64::MAX,
        }
    }
}

/// A larger X leaves the cost unpayable (CR 601.2h): beside `pips`, the
/// caster can pay at most `max_generic_payable` generic mana, and the
/// cost's generic part is `generic_besides_x` plus `x_symbol_count` for
/// each X.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XBound {
    /// The cost's symbols other than generic, the same at every X: not the
    /// whole cost. The generic maximum is only true beside them, since a
    /// mana that pays a pip pays no generic, so the why names them with it.
    pub pips: ManaCost,
    pub max_generic_payable: u64,
    pub generic_besides_x: i64,
    pub x_symbol_count: u64,
}

/// The values of X `caster` may announce for a spell whose total, with X a
/// variable, is `total`; `None` when no X can be announced, which reverses
/// the cast (CR 601.2e, 732.1).
pub fn legal_x_values(
    game: &GameState,
    caster: PlayerId,
    total: &TotalCostInX,
    x_cant_be_zero: bool,
) -> Option<LegalXValues> {
    legal_x_values_beside_costs_of(game, caster, total, x_cant_be_zero, None)
}

/// CR 107.3f — the values of the X in a payment made as an effect resolves
/// ("you may pay {X}{U}"), `mana` as written beside `others`, that `payer`
/// can pay: the cast's own closed form, over a total no cost change touches.
/// `source` is the permanent whose text asks, which a cost of its own rules
/// out as a mana source. The caller has found X = 0 payable (CR 118.3), so
/// an interval from 0 always comes back.
pub fn payable_values_of_x(game: &GameState, payer: PlayerId, mana: &ManaCost, others: &[Cost], source: Option<ObjectId>) -> OfferedNumbers {
    let total = TotalCostInX::of_a_payment(mana, others);
    legal_x_values_beside_costs_of(game, payer, &total, false, source)
        .map_or(OfferedNumbers::Interval { at_least: 0, at_most: 0 }, |values| values.offered)
}

/// [`legal_x_values`], the other costs those of `source`, a permanent whose
/// own {T} or sacrifice they may be; `None` for a spell, which has none.
fn legal_x_values_beside_costs_of(
    game: &GameState,
    caster: PlayerId,
    total: &TotalCostInX,
    x_cant_be_zero: bool,
    source: Option<ObjectId>,
) -> Option<LegalXValues> {
    let at_least = u64::from(x_cant_be_zero);
    let Some(x_symbol_count) = NonZeroU64::new(total.mana.x_symbol_count()) else {
        return (!x_cant_be_zero).then_some(LegalXValues {
            offered: OfferedNumbers::Interval { at_least: 0, at_most: 0 },
            x_cant_be_zero,
            bound: None,
        });
    };
    let non_mana = NonManaCosts { source, costs: &total.non_mana };
    let pips = total.mana.pips();
    let max_generic_payable =
        ManaSupply::read(game, caster).max_generic_payable_alongside(game, &pips, &non_mana)?;
    let at_most = total.mana.generic_left_for_x(max_generic_payable)? / x_symbol_count;
    if at_most < at_least {
        return None;
    }
    #[cfg(debug_assertions)]
    audit(game, caster, total, at_most, &non_mana);
    Some(LegalXValues {
        offered: OfferedNumbers::Interval { at_least, at_most },
        x_cant_be_zero,
        bound: Some(XStop::Mana(XBound {
            pips,
            max_generic_payable,
            generic_besides_x: total.mana.generic_besides_x(),
            x_symbol_count: x_symbol_count.get(),
        })),
    })
}

/// The amounts of "any amount of `unit`" `payer` can pay beside `costs` as an
/// effect resolves, which they can pay alone (the caller's CR 118.3 check):
/// from none to the most their pool and mana abilities can make (CR 605.3a).
/// "Any amount of mana" is generic mana, so it is an X and the closed form's
/// ([`payable_values_of_x`]). A colored unit (Leyline Tyrant's {R}) is no
/// generic mana, so the check itself is asked: one more `unit` is never
/// easier to pay than one fewer, so the offer is an interval, its top found
/// by doubling and halving. `source` is the permanent whose text asks, which
/// a cost of its own rules out as a mana source. A unit of no mana value,
/// which any amount of pays, offers none but 0, so the search always ends.
pub fn payable_amounts_of_any_amount(
    game: &GameState,
    payer: PlayerId,
    costs: &[Cost],
    unit: &ManaCost,
    source: Option<ObjectId>,
) -> OfferedNumbers {
    if unit.symbols.iter().all(|symbol| symbol.mana_value() == 0) {
        return OfferedNumbers::Interval { at_least: 0, at_most: 0 };
    }
    let others: Vec<Cost> = costs.iter().filter(|cost| !matches!(cost, Cost::Mana(_))).cloned().collect();
    let fixed = Cost::mana_part(costs);
    if unit.symbols.iter().all(|symbol| matches!(symbol, ManaSymbol::Generic)) {
        let one_x_a_generic = std::iter::repeat_n(ManaSymbol::X, unit.symbols.len());
        let with_x = ManaCost::from_symbols(fixed.symbols.iter().copied().chain(one_x_a_generic).collect());
        return payable_values_of_x(game, payer, &with_x, &others, source);
    }
    let non_mana = NonManaCosts { source, costs: &others };
    let supply = std::cell::OnceCell::new();
    let payable =
        |amount: u64| crate::oracle::mana_helpers::mana_payable(game, payer, &fixed.plus_amount_of(unit, amount), &non_mana, &supply);
    let (mut most, mut past) = (0, 1);
    while payable(past) {
        most = past;
        past *= 2;
    }
    while past - most > 1 {
        let between = most + (past - most) / 2;
        if payable(between) {
            most = between;
        } else {
            past = between;
        }
    }
    OfferedNumbers::Interval { at_least: 0, at_most: most }
}

/// The closed form, asked again by the check it stands for: every X up to a
/// small bound and eight past it, or a large bound and one past it, each
/// total built by the cast's own arithmetic and asked of the gate's
/// predicate. A cost that a larger X makes cheaper, or a shape the closed
/// form misreads, fails here in a debug test or fuzz run. So does a board
/// past the choice search's cap (`mana_supply`'s `MAX_CHOICE_LEAVES`), where
/// the check leans yes at every X and the closed form only to its upper
/// bound: no fuzz board has come near it.
#[cfg(debug_assertions)]
fn audit(game: &GameState, caster: PlayerId, total: &TotalCostInX, at_most: u64, non_mana: &NonManaCosts<'_>) {
    let supply = std::cell::OnceCell::new();
    let checked: Vec<u64> = if at_most < 64 { (0..=at_most + 8).collect() } else { vec![at_most, at_most + 1] };
    for x in checked {
        let payable = crate::oracle::mana_helpers::mana_payable(game, caster, &total.mana.at(x), non_mana, &supply);
        let expected = x <= at_most;
        assert_eq!(payable, expected, "the closed form says X = {x} is {}payable, the check says otherwise", if expected { "" } else { "not " });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::printings::{doubling_cube, goblin_electromancer, mountain, plains, thalia_guardian_of_thraben, trinisphere};
    use crate::engine::cost_determination::total_cost_in_x;
    use crate::objects::card_data::{CardData, CardDataBuilder};
    use crate::test_support::{put_in_hand, put_on_battlefield, setup_two_player_game};
    use crate::types::card_types::CardType;
    use crate::types::ids::ObjectId;
    use crate::types::costs::{AdditionalCost, AlternativeCost, Cost};
    use crate::types::mana::{ManaSymbol, ManaType};
    use std::sync::Arc;

    const X: ManaSymbol = ManaSymbol::X;
    const R: ManaSymbol = ManaSymbol::Colored(ManaType::Red);
    const W: ManaSymbol = ManaSymbol::Colored(ManaType::White);

    /// A sorcery costing `symbols`, registered nowhere.
    fn sorcery(symbols: &[ManaSymbol]) -> CardDataBuilder {
        CardDataBuilder::new("Ember Lesson").card_type(CardType::Sorcery).mana_cost(ManaCost::from_symbols(symbols.to_vec()))
    }

    /// Player 0 with `mountains` Mountains, and `card` in hand.
    fn board(mountains: usize, card: Arc<CardData>) -> (GameState, ObjectId) {
        let mut game = setup_two_player_game();
        for _ in 0..mountains {
            put_on_battlefield(&mut game, mountain(), 0);
        }
        let spell = put_in_hand(&mut game, card, 0);
        (game, spell)
    }

    fn values(game: &GameState, spell: ObjectId) -> Option<LegalXValues> {
        values_with(game, spell, None, &[])
    }

    fn values_with(
        game: &GameState,
        spell: ObjectId,
        alt: Option<&AlternativeCost>,
        additional: &[&AdditionalCost],
    ) -> Option<LegalXValues> {
        let card = &game.objects[&spell].card_data;
        let total = total_cost_in_x(game, spell, card.mana_cost.as_ref().unwrap(), alt, additional);
        legal_x_values(game, 0, &total, card.x_cant_be_zero)
    }

    fn offered(game: &GameState, spell: ObjectId) -> OfferedNumbers {
        values(game, spell).unwrap().offered
    }

    /// Five Mountains pay `{X}{R}` up to X = 4, and the why's numbers are the
    /// closed form's: four generic beside `{R}`, one a X.
    /// "Choose X" past its modes: an interval is cut at the modes, a set keeps
    /// the values within them, and a least past them leaves none, which
    /// reverses the cast. Values the modes do not reach are kept whole.
    #[test]
    fn the_modes_cap_x_in_each_shape_of_offer() {
        let capped = LegalXValues::zero_through(5).capped_at_modes(3).expect("0 through 3 is left");
        assert_eq!(capped.offered, OfferedNumbers::Interval { at_least: 0, at_most: 3 });
        assert_eq!(capped.bound, Some(XStop::Modes(3)));

        let set = LegalXValues { offered: OfferedNumbers::Set(vec![1, 2, 4, 6]), ..LegalXValues::zero_through(6) };
        let capped = set.capped_at_modes(3).expect("1 and 2 are left");
        assert_eq!(capped.offered, OfferedNumbers::Set(vec![1, 2]));

        let past = LegalXValues { offered: OfferedNumbers::Interval { at_least: 4, at_most: 6 }, ..LegalXValues::zero_through(6) };
        assert_eq!(past.capped_at_modes(3), None, "the least X is past the modes");
        let gaps = LegalXValues { offered: OfferedNumbers::Set(vec![4, 5]), ..LegalXValues::zero_through(5) };
        assert_eq!(gaps.capped_at_modes(3), None);

        let within = LegalXValues::zero_through(2);
        assert_eq!(within.clone().capped_at_modes(3), Some(within), "the mana stops X first, and still says so");
    }

    #[test]
    fn the_most_is_what_the_board_pays_beside_the_pips() {
        let (game, spell) = board(5, sorcery(&[X, R]).build());
        assert_eq!(
            values(&game, spell),
            Some(LegalXValues {
                offered: OfferedNumbers::Interval { at_least: 0, at_most: 4 },
                x_cant_be_zero: false,
                bound: Some(XStop::Mana(XBound {
                    pips: ManaCost::from_symbols(vec![R]),
                    max_generic_payable: 4,
                    generic_besides_x: 0,
                    x_symbol_count: 1,
                })),
            })
        );
    }

    /// Two X symbols each pay the announced X (CR 107.3a).
    #[test]
    fn each_x_symbol_pays_x() {
        let (game, spell) = board(5, sorcery(&[X, X, R]).build());
        assert_eq!(offered(&game, spell), OfferedNumbers::Interval { at_least: 0, at_most: 2 });
    }

    /// A `{1}` reduction absorbs one X (§3.7): Goblin Electromancer makes
    /// X = 4 cost `{3}{R}`, four Mountains.
    #[test]
    fn a_reduction_absorbs_part_of_x() {
        let (mut game, spell) = board(4, sorcery(&[X, R]).build());
        put_on_battlefield(&mut game, goblin_electromancer(), 0);
        assert_eq!(offered(&game, spell), OfferedNumbers::Interval { at_least: 0, at_most: 4 });
    }

    /// Thalia's `{1}` more takes one X back.
    #[test]
    fn an_increase_takes_part_of_x() {
        let (mut game, spell) = board(4, sorcery(&[X, R]).build());
        put_on_battlefield(&mut game, thalia_guardian_of_thraben(), 1);
        assert_eq!(offered(&game, spell), OfferedNumbers::Interval { at_least: 0, at_most: 2 });
    }

    /// Trinisphere raises `{X}{R}` to three mana below X = 2, so three
    /// Mountains pay X from 0 to 2, and two pay none.
    #[test]
    fn a_floor_on_the_total_bounds_x_from_below_too() {
        let (mut game, spell) = board(3, sorcery(&[X, R]).build());
        put_on_battlefield(&mut game, trinisphere(), 1);
        assert_eq!(offered(&game, spell), OfferedNumbers::Interval { at_least: 0, at_most: 2 });
        let (mut game, spell) = board(2, sorcery(&[X, R]).build());
        put_on_battlefield(&mut game, trinisphere(), 1);
        assert_eq!(values(&game, spell), None);
    }

    /// Doubling Cube under a Plains and six Mountains: the seven mana less
    /// the Cube's `{3}` leave `{W}{R}{R}{R}`, doubled to eight, so `{X}{W}`
    /// is paid up to X = 7, one more than the lands alone.
    #[test]
    fn a_pool_multiplier_raises_the_most() {
        let (mut game, spell) = board(6, sorcery(&[X, W]).build());
        put_on_battlefield(&mut game, plains(), 0);
        assert_eq!(offered(&game, spell), OfferedNumbers::Interval { at_least: 0, at_most: 6 });
        put_on_battlefield(&mut game, doubling_cube(), 0);
        assert_eq!(offered(&game, spell), OfferedNumbers::Interval { at_least: 0, at_most: 7 });
    }

    /// "X can't be 0" sets the least, and a board that pays only `{R}` pays
    /// no legal X.
    #[test]
    fn x_cant_be_zero_sets_the_least() {
        let (game, spell) = board(1, sorcery(&[X, R]).x_cant_be_zero().build());
        assert_eq!(values(&game, spell), None);
        let (game, spell) = board(2, sorcery(&[X, R]).x_cant_be_zero().build());
        let legal = values(&game, spell).unwrap();
        assert_eq!((legal.offered, legal.x_cant_be_zero), (OfferedNumbers::Interval { at_least: 1, at_most: 1 }, true));
    }

    /// CR 601.2b announces X only for "a variable cost that will be paid",
    /// and 107.3b says the same of a free cast: an alternative cost with no
    /// X leaves 0 the only legal value, and none under "X can't be 0".
    // COVERS-PARTIAL: ATOM-107.3b-001
    #[test]
    fn an_alternative_cost_with_no_x_holds_x_at_zero() {
        let free = AlternativeCost::Custom("Free".to_string(), Vec::new());
        let (game, spell) = board(5, sorcery(&[X, R]).build());
        assert_eq!(
            values_with(&game, spell, Some(&free), &[]),
            Some(LegalXValues { offered: OfferedNumbers::Interval { at_least: 0, at_most: 0 }, x_cant_be_zero: false, bound: None })
        );
        let (game, spell) = board(5, sorcery(&[X, R]).x_cant_be_zero().build());
        assert_eq!(values_with(&game, spell, Some(&free), &[]), None);
    }

    /// An alternative cost's own X is bounded by its own total: miracle's
    /// `{X}{R}` on a `{X}{R}{R}` card, three Mountains.
    #[test]
    fn an_alternative_costs_x_is_bounded_by_that_cost() {
        let miracle = AlternativeCost::Custom("Miracle".to_string(), vec![Cost::Mana(ManaCost::from_symbols(vec![X, R]))]);
        let (game, spell) = board(3, sorcery(&[X, R, R]).build());
        assert_eq!(offered(&game, spell), OfferedNumbers::Interval { at_least: 0, at_most: 1 });
        assert_eq!(values_with(&game, spell, Some(&miracle), &[]).unwrap().offered, OfferedNumbers::Interval { at_least: 0, at_most: 2 });
    }

    /// A kicker announced before X takes its share first, and a kicker the
    /// board cannot pay beside the least X leaves no legal X.
    #[test]
    fn an_announced_kicker_narrows_the_most() {
        let kicker = |generic| AdditionalCost::Kicker(vec![Cost::Mana(ManaCost::build(&[], generic))]);
        let (game, spell) = board(5, sorcery(&[X, R]).build());
        assert_eq!(values_with(&game, spell, None, &[&kicker(2)]).unwrap().offered, OfferedNumbers::Interval { at_least: 0, at_most: 2 });
        assert_eq!(values_with(&game, spell, None, &[&kicker(5)]), None);
    }

    /// "Any amount of {R}" is what the board makes of red: three Mountains up
    /// to three, a pool of {R}{R} two more, still five past a {W} the Plains
    /// pays; and a unit of no mana value offers 0 alone, so the search ends.
    #[test]
    fn any_amount_of_red_is_the_red_the_board_makes() {
        let red = ManaCost::from_symbols(vec![R]);
        let mut game = setup_two_player_game();
        for _ in 0..3 {
            put_on_battlefield(&mut game, mountain(), 0);
        }
        put_on_battlefield(&mut game, plains(), 0);
        let upto = |most| OfferedNumbers::Interval { at_least: 0, at_most: most };
        assert_eq!(payable_amounts_of_any_amount(&game, 0, &[], &red, None), upto(3));
        game.players[0].mana_pool.add(ManaType::Red, 2);
        assert_eq!(payable_amounts_of_any_amount(&game, 0, &[], &red, None), upto(5));
        let white = [Cost::Mana(ManaCost::from_symbols(vec![W]))];
        assert_eq!(payable_amounts_of_any_amount(&game, 0, &white, &red, None), upto(5), "the Plains pays the {{W}}");
        assert_eq!(payable_amounts_of_any_amount(&game, 0, &[], &ManaCost::from_symbols(vec![X]), None), upto(0));
    }

    /// "Any amount of mana" and "pay {X}{W}" read the closed form: a pool of
    /// {R}{R}, three Mountains and a Plains make six, five past the {W}, and
    /// a unit of {2} fits three times in six.
    #[test]
    fn any_amount_of_mana_and_an_x_read_the_closed_form() {
        let mut game = setup_two_player_game();
        for _ in 0..3 {
            put_on_battlefield(&mut game, mountain(), 0);
        }
        put_on_battlefield(&mut game, plains(), 0);
        game.players[0].mana_pool.add(ManaType::Red, 2);
        let upto = |most| OfferedNumbers::Interval { at_least: 0, at_most: most };
        assert_eq!(payable_amounts_of_any_amount(&game, 0, &[], &ManaCost::build(&[], 1), None), upto(6));
        assert_eq!(payable_amounts_of_any_amount(&game, 0, &[], &ManaCost::build(&[], 2), None), upto(3));
        assert_eq!(payable_values_of_x(&game, 0, &ManaCost::from_symbols(vec![X, W]), &[], None), upto(5));
    }

    #[test]
    fn the_offer_says_whether_it_has_one_value_and_where_it_stops() {
        assert!(OfferedNumbers::Interval { at_least: 2, at_most: 2 }.has_one_value());
        assert!(!OfferedNumbers::Interval { at_least: 0, at_most: 2 }.has_one_value());
        assert!(OfferedNumbers::Set(vec![4]).has_one_value());
        let tamiyo = OfferedNumbers::Set(vec![0, 1, 4, 6, 7]);
        assert!(!tamiyo.has_one_value());
        assert_eq!((tamiyo.at_least(), tamiyo.at_most()), (0, 7));
    }
}
