//! Sparse counter storage, live targeting and independent payments.
use crate::{
    forks::{aim, branch},
    support::*,
};
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FATE: CounterKind = CounterKind::Fate;
const MARKED: TargetPlan = one(TargetRule::Filtered {
    base: &TargetRule::CREATURE,
    predicate: &TargetPredicate::HasCounter(FATE),
});

const BLINK: CardRules = CardRules {
    effect: Effect::Spell(
        MARKED,
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

const EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        MARKED,
        &[
            Instruction::EXILE,
            Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};

const ADD: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::put_counters(Subject::Targets, FATE, 1)],
    ),
    ..CardRules::EMPTY
};

const GROW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Proliferate(AmountValue::Fixed(1))],
    ),
    ..CardRules::EMPTY
};

const SPEND: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(FATE), 1)),
            ..ActivationCost::mana_and_tap(ManaCost::BLACK)
        },
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

#[test]
fn fate_preserves_named_counter_and_action_encoding() {
    assert_eq!(CounterKind::ALL[122], CounterKind::Manifestation);
    assert_eq!(CounterKind::ALL[123], FATE);
    assert_eq!(FATE.history_bit(), 1u128 << 123);
    assert!(FATE.is_named());
    let mut payment = Counters::of(FATE, 3);
    payment.add(CounterKind::Manifestation, 2);
    assert_eq!(
        CounterAmounts::from(&payment).named_mask(),
        FATE.history_bit() | CounterKind::Manifestation.history_bit()
    );
    let wire = serde_json::to_value(&payment).unwrap();
    assert_eq!(
        wire["named"],
        serde_json::json!([["Manifestation", 2], ["Fate", 3]])
    );
    assert_eq!(
        serde_json::from_value::<Counters>(wire.clone()).unwrap(),
        payment
    );
    for bad in [
        serde_json::json!([["Fate", 0]]),
        serde_json::json!([["Fate", 1], ["Fate", 2]]),
    ] {
        let mut invalid = wire.clone();
        invalid["named"] = bad;
        assert!(serde_json::from_value::<Counters>(invalid).is_err());
    }
    let action = Action::AnnounceActivate {
        card: 3,
        ability: 0,
        counter_payment: payment,
    };
    assert_eq!(
        serde_json::from_value::<Action>(serde_json::to_value(&action).unwrap()).unwrap(),
        action
    );
}

#[test]
fn fate_is_public_and_proliferates_with_other_kinds_transactionally() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &ADD), (named("Shock"), &GROW)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let object = g.object_ref(bear);
    let add = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, add, Some(Target::Card(bear)));
    settle(&mut g);
    g.add_counter(bear, CounterKind::PlusOne, 1);
    g.add_counter(bear, CounterKind::Verse, 2);
    for viewer in [p, p.other()] {
        let observation = g.observe(viewer);
        let view = observation
            .objects
            .iter()
            .find(|o| o.reference == object)
            .unwrap();
        assert_eq!(view.counters.get(FATE), 1);
    }
    let grow = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, grow, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let pick = Action::ProliferatePermanent { object };
    branch(&mut g, pick.clone());
    reject(&mut g, pick);
    let mut overflow = g.clone();
    overflow.set_counters(bear, Counters::of(FATE, u64::MAX));
    let saved = overflow.snapshot();
    let revision = overflow.revision();
    assert!(matches!(
        overflow.apply(p, Action::FinishProliferate),
        Err(Error::CapacityExceeded(_))
    ));
    assert_eq!(overflow.snapshot(), saved);
    assert_eq!(overflow.revision(), revision);
    branch(&mut g, Action::FinishProliferate);
    settle(&mut g);
    assert_eq!(g.counter_count(bear, FATE), 2);
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 2);
    assert_eq!(g.counter_count(bear, CounterKind::Verse), 3);
}

#[test]
fn fate_predicate_rechecks_exact_object_then_uses_its_last_controller() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &BLINK), (named("Shock"), &EXILE)]);
    let p = Player::P1;
    for (name, blink) in [("Opt", true), ("Shock", false)] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, name, Zone::Hand);
        let body = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let land = put(&mut g, p, "Forest", Zone::Battlefield);
        let original = g.object_ref(body);
        g.add_counter(land, FATE, 1);
        g.add_counter(other, CounterKind::Manifestation, 1);
        let cast_action = Action::AnnounceCast { card: spell };
        reject(&mut g, cast_action.clone());
        g.add_counter(body, FATE, 1);
        branch(&mut g, cast_action);
        for invalid in [land, other] {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(invalid),
                },
            );
        }
        aim(&mut g, Target::Card(body));
        pay(&mut g);
        let mut removed = g.clone();
        removed.set_counters(body, Counters::of(CounterKind::Verse, 1));
        settle(&mut removed);
        assert_eq!(removed.object_ref(body), original);
        assert_eq!(removed.hand_count(p), 0);
        let mut stale = g.clone();
        stale.move_object(body, Zone::Exile);
        stale.move_object(body, Zone::Battlefield);
        stale.add_counter(body, FATE, 1);
        let fresh = stale.object_ref(body);
        settle(&mut stale);
        assert_eq!(stale.object_ref(body), fresh);
        assert_eq!(stale.counter_count(body, FATE), 1);
        g.change_controller(original, p.other());
        settle(&mut g);
        assert_ne!(g.object_ref(body), original);
        assert_eq!(g.counter_count(body, FATE), 0);
        assert_eq!(g.hand_count(p), 0);
        if blink {
            assert!(g.on_battlefield(body));
            assert_eq!(g.object_view(body).controller, p);
            assert_eq!(g.hand_count(p.other()), 0);
        } else {
            assert_eq!(g.object_view(body).zone, Zone::Exile);
            assert_eq!(g.hand_count(p.other()), 2);
        }
    }
}

#[test]
fn mixed_counter_payment_cannot_substitute_another_named_kind() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SPEND)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spend = |kind| Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::of(kind, 1),
    };
    g.add_counter(card, CounterKind::Manifestation, 1);
    reject(&mut g, spend(FATE));
    g.add_counter(card, FATE, 1);
    reject(&mut g, spend(CounterKind::Manifestation));
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, spend(FATE));
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    let saved = g.snapshot();
    branch(&mut g, spend(FATE));
    reject(&mut g, Action::PayCosts { payment: [0; 6] });
    assert_eq!(g.counter_count(card, FATE), 1);
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 0],
        },
    );
    assert!(g.object_view(card).tapped);
    assert_eq!(g.counter_count(card, FATE), 0);
    assert_eq!(g.counter_count(card, CounterKind::Manifestation), 1);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
    g.restore(&saved).unwrap();
    assert_eq!(g.snapshot(), saved);
}
