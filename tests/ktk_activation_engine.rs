//! Quantity-based activated costs, including X = 0.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};
#[path = "support/ktk_activation.rs"]
mod costs;
use costs::{COUNTERS_X, EXILE_X};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn activated_exile_x_needs_both_mana_and_graveyard_cards() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXILE_X)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let first = put(&mut g, p, "Island", Zone::Graveyard);
    let second = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Forest", Zone::Graveyard);
    for (mana, maximum) in [(1, 1), (4, 2)] {
        let mut branch = g.clone();
        branch.state.players[p.index()].mana = [0, 0, 0, 0, 0, mana];
        act(&mut branch, activate(source, 0));
        assert_eq!(
            branch.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum
            }]
        );
        reject(&mut branch, Action::ChooseX { value: maximum + 1 });
        assert!(branch.x_choice().unwrap().contains(0));
    }
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    let target = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
    let saved = g.snapshot();
    let exile = |id| Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    };
    let (a, b, other) = (exile(first), exile(second), exile(foreign));
    act(&mut g, activate(source, 0));
    choose_x_target(&mut g, 2, target);
    act(&mut g, Action::BeginOrderedCosts);
    choose_clause(&mut g, CastCostClause::Additional);
    reject(&mut g, other);
    act(&mut g, a.clone());
    reject(&mut g, a);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert!(g.observe(p.other()).additional_cost.is_none());
    act(&mut g, b);
    choose_clause(&mut g, CastCostClause::Mana);
    pay(&mut g);
    assert_eq!(g.state.stack[0].x, Some(2));
    assert!(g.object_view(source).tapped);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.object_view(first).zone, Zone::Exile);
    assert_eq!(g.object_view(second).zone, Zone::Exile);
    assert_eq!(g.object_view(foreign).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, target), (3, 3));
    g.restore(&saved).unwrap();
    assert_eq!(g.snapshot(), saved);
}

fn choose_x_target(g: &mut Game, value: u32, target: CardId) {
    act(g, Action::ChooseX { value });
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Player(Player::P0),
        },
    );
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn choose_clause(g: &mut Game, clause: CastCostClause) {
    let costs = g
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap();
    let index = costs
        .clauses
        .iter()
        .position(|entry| !entry.paid && entry.clause == clause)
        .unwrap();
    act(
        g,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

#[test]
fn activated_counter_x_counts_units_on_controlled_creatures_only() {
    let card = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(card, &COUNTERS_X)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, card, Zone::Battlefield);
    let ours = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.add_counter(ours, CounterKind::PlusOne, 50);
    g.add_counter(ours, CounterKind::Loyalty, 5);
    g.add_counter(enemy, CounterKind::PlusOne, 7);
    g.add_counter(source, CounterKind::PlusOne, 3);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut g, activate(source, 0));
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    act(&mut g, activate(source, 0));
    assert_eq!(
        g.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 50
        }]
    );
    check_numeric_proposal(&g, Action::ChooseX { value: 50 }, true);
    check_numeric_proposal(&g, Action::ChooseX { value: 51 }, false);
    reject(&mut g, Action::ChooseX { value: 51 });
}

#[test]
fn activated_counter_x_can_split_payment_and_use_the_target_as_a_bearer() {
    let card = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(card, &COUNTERS_X)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, card, Zone::Battlefield);
    let target = put(&mut g, p, "Shivan Dragon", Zone::Battlefield);
    let ally = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    for (id, amount) in [(source, 1), (target, 1), (ally, 2), (enemy, 1)] {
        g.add_counter(id, CounterKind::PlusOne, amount);
    }
    g.add_counter(target, CounterKind::Loyalty, 1);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    let choice = |id| Action::ChooseCreatureCounterCost {
        object: g.object_ref(id),
        counter: CounterKind::PlusOne,
    };
    let [a, b, wrong_kind, wrong_owner] = [target, ally, source, enemy].map(choice);
    act(&mut g, activate(source, 0));
    choose_x_target(&mut g, 3, target);
    pay(&mut g);
    choose_clause(&mut g, CastCostClause::Additional);
    reject(&mut g, wrong_kind);
    reject(&mut g, wrong_owner);
    let loyalty = Action::ChooseCreatureCounterCost {
        object: g.object_ref(target),
        counter: CounterKind::Loyalty,
    };
    reject(&mut g, loyalty);
    act(&mut g, a.clone());
    reject(&mut g, a);
    assert_eq!(g.counter_count(target, CounterKind::PlusOne), 1);
    act(&mut g, b.clone());
    let saved = g.snapshot();
    let index = g
        .legal_actions()
        .iter()
        .position(|action| action == &b)
        .unwrap();
    let mut branch = g.clone();
    branch.apply_index(p, branch.revision(), index).unwrap();
    act(&mut g, b);
    assert_eq!(branch.snapshot(), g.snapshot());
    assert_eq!(g.state.stack[0].x, Some(3));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.counter_count(target, CounterKind::PlusOne), 0);
    assert_eq!(g.counter_count(ally, CounterKind::PlusOne), 0);
    assert_eq!(stats(&g, target), (5, 5));
    settle(&mut g);
    assert_eq!(stats(&g, target), (2, 2));
    branch.restore(&saved).unwrap();
    assert_eq!(branch.snapshot(), saved);
}

#[test]
fn zero_omits_the_material_but_still_requires_a_target_and_fixed_costs() {
    let card = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(card, &COUNTERS_X), (Card::HillGiant, &EXILE_X)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, card, Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    reject(&mut g, activate(source, 0));
    let creature = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    for id in [source, creature] {
        act(&mut g, activate(id, 0));
        assert_eq!(
            g.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum: 0
            }]
        );
        choose_x_target(&mut g, 0, creature);
        pay(&mut g);
        assert_eq!(g.state.stack[0].x, Some(0));
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        settle(&mut g);
        assert_eq!(stats(&g, creature), (4, 5));
    }
    assert!(g.object_view(creature).tapped);
}

const OUTLAST_PRICE: ManaCost = ManaCost::with_symbols(2, &[ChoiceColor::White]);
const WARRIOR: Card = Card::from_catalogue_id(15994);
const OUTLAST: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility::outlast(OUTLAST_PRICE),
        // The same timing, cost and result without the keyword.
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(OUTLAST_PRICE),
                &[Instruction::put_counters(
                    Subject::Source,
                    CounterKind::PlusOne,
                    1,
                )],
            )
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfOutlastActivated,
        &[Instruction::create_tokens(WARRIOR, 1)],
    )],
    ..CardRules::EMPTY
};

#[test]
fn outlast_observes_its_own_paid_activation_before_resolution() {
    const COUNTER: CardRules = CardRules {
        effect: Effect::Spell(one(TargetRule::ABILITY), &[Instruction::Counter]),
        ..CardRules::EMPTY
    };
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::ABILITY),
            &[Instruction::COPY_TARGET_ABILITY],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &OUTLAST),
        (Card::Shock, &COUNTER),
        (opt, &COPY),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let other = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let counter = spawn(&mut g, p, Card::Shock, Zone::Hand);
    let copy = spawn(&mut g, p, opt, Zone::Hand);
    let action = activate(source, 0);
    g.state.step = Step::Upkeep;
    reject(&mut g, action.clone());
    g.state.step = Step::Main1;
    g.state.objects[source as usize].summoning_sick = true;
    reject(&mut g, action.clone());
    g.state.objects[source as usize].summoning_sick = false;
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    reject(&mut g, action.clone());
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 2];
    let mut plain = g.clone();
    act(&mut plain, activate(source, 1));
    pay(&mut plain);
    assert_eq!(plain.state.stack.len(), 1);
    settle(&mut plain);
    assert_eq!(plain.counter_count(source, CounterKind::PlusOne), 1);

    act(&mut g, action);
    assert!(g.state.stack.is_empty());
    let before = g.snapshot();
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.object_view(source).tapped);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(
        g.state.stack[1].source.unwrap().object,
        g.object_ref(source)
    );
    let warriors = |game: &Game| {
        game.state
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.card == WARRIOR && o.controller == p)
            .count()
    };
    let original = g.state.stack[0].id;
    let mut countered = g.clone();
    countered.state.players[p.index()].mana = [1, 0, 0, 1, 0, 2];
    reject(&mut countered, activate(other, 0));
    cast(&mut countered, counter, Some(Target::Stack(original)));
    settle(&mut countered);
    assert_eq!(countered.counter_count(source, CounterKind::PlusOne), 0);
    assert_eq!(warriors(&countered), 1);

    let mut copied = g.clone();
    copied.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut copied, copy, Some(Target::Stack(original)));
    for _ in 0..12 {
        if copied.state.stack.is_empty() {
            break;
        }
        choose(&mut copied, |a| {
            matches!(a, Action::FinishStackTargets | Action::Pass)
        });
    }
    assert_eq!(copied.counter_count(source, CounterKind::PlusOne), 2);
    assert_eq!(warriors(&copied), 1);

    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(warriors(&g), 1);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
    g.restore(&before).unwrap();
    assert_eq!(g.snapshot(), before);
    assert_eq!(warriors(&g), 0);
}
