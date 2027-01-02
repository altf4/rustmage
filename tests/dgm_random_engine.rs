//! Random targets use the initial legal set, before responses, with no later reroll.
use crate::{activation, forks::branch, passes, pay_if_pending, support::*};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
    rng::Rng,
};

fn rules() -> fixture_rules::Guard {
    const PILOT: CardRules = CardRules {
        effect: Effect::Creature(0, 2),
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::TAP,
            TargetPlan::Random(TargetRule::Any),
            &[Instruction::damage(2)],
        )],
        ..CardRules::EMPTY
    };
    const FIGHTER: CardRules = CardRules {
        effect: Effect::Creature(4, 5),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Random(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::FightSource],
        }],
        ..CardRules::EMPTY
    };
    fixture_rules::activate(&[
        (Card::from_name("Goblin Piker").unwrap(), &PILOT),
        (Card::HillGiant, &FIGHTER),
    ])
}

#[test]
fn a_random_activation_has_no_direct_shortcut_and_locks_one_public_legal_target() {
    let _rules = rules();
    let mut base = scenario(P);
    let source = put(&mut base, P, "Goblin Piker", Battlefield);
    let bear = put(&mut base, Q, "Bear Cub", Battlefield);
    put(&mut base, Q, "Gladecover Scout", Battlefield);
    put(&mut base, Q, "Master of Waves", Battlefield);
    let walker = put(&mut base, Q, "Liliana of the Dark Realms", Battlefield);
    base.add_counter(walker, CounterKind::Loyalty, 4);
    let battle = put(&mut base, Q, "Invasion of Zendikar", Battlefield);
    base.add_counter(battle, CounterKind::Defense, 4);
    let legal = [
        Target::Player(P),
        Target::Player(Q),
        Target::Card(bear),
        Target::Card(source),
        Target::Card(walker),
        Target::Card(battle),
    ];
    let original = base.state.rng;
    base.state.objects[source as usize].summoning_sick = true;
    reject(&mut base, activation(source, 0));
    base.state.objects[source as usize].summoning_sick = false;
    assert!(
        !base
            .legal_actions()
            .iter()
            .any(|action| { matches!(action, Action::Activate {card, ..} if *card == source) })
    );
    reject(
        &mut base,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    assert_eq!(base.state.rng, original);
    let mut seen = Vec::new();
    for seed in 0..96 {
        let mut g = base.clone();
        g.state.rng = Rng(seed);
        let mut expected = g.state.rng;
        expected.below(legal.len() as u64);
        branch(&mut g, activation(source, 0));
        pay_if_pending(&mut g);
        assert_eq!(g.state.rng, expected);
        assert_eq!(g.state.pending, Pending::Priority);
        let bound = g.state.stack[0].targets[0];
        assert!(legal.contains(&bound.target), "{bound:?}");
        for p in [P, Q] {
            assert_eq!(g.observe(p).stack[0].targets[0], bound);
        }
        if !seen.contains(&bound.target) {
            seen.push(bound.target);
        }
        if bound.target == Target::Card(bear) {
            g.move_object(bear, Graveyard);
            g.move_object(bear, Battlefield);
            settle(&mut g);
            assert!(g.on_battlefield(bear));
            assert_eq!(g.state.rng, expected);
        }
        if seen.len() == legal.len() {
            break;
        }
    }
    assert_eq!(seen.len(), legal.len());
}

#[test]
fn an_entry_fight_filters_protection_and_hexproof_and_never_replaces_a_departed_target() {
    let _rules = rules();
    let mut base = scenario(P);
    let source = put(&mut base, P, "Hill Giant", Hand);
    put(&mut base, Q, "Gladecover Scout", Battlefield);
    put(&mut base, Q, "Master of Waves", Battlefield);
    put(&mut base, P, "Bear Cub", Battlefield);
    let mut none = base.clone();
    let before = none.state.rng;
    cast(&mut none, source, None);
    settle(&mut none);
    assert_eq!(none.state.rng, before);
    assert!(none.state.stack.is_empty());
    let first = put(&mut base, Q, "Grizzly Bears", Battlefield);
    let second = put(&mut base, Q, "Wind Drake", Battlefield);
    let mut chosen = Vec::new();
    for seed in 0..24 {
        let mut g = base.clone();
        g.state.rng = Rng(seed);
        cast(&mut g, source, None);
        passes(&mut g);
        assert_eq!(g.state.pending, Pending::Priority);
        let target = g.state.stack[0].targets[0].object.unwrap();
        assert!([first, second].contains(&target.card));
        chosen.push(target.card);
        let before = g.state.rng;
        let mut stale = g.clone();
        stale.move_object(target.card, Graveyard);
        settle(&mut stale);
        assert_eq!(stale.state.rng, before);
        let survivor = if target.card == first { second } else { first };
        assert!(stale.on_battlefield(survivor));
        let mut gone = g.clone();
        gone.move_object(source, Graveyard);
        settle(&mut gone);
        assert!(gone.on_battlefield(target.card));
        settle(&mut g);
        assert_eq!(g.object_view(target.card).zone, Graveyard);
        assert!(g.on_battlefield(source));
        if chosen.contains(&first) && chosen.contains(&second) {
            return;
        }
    }
    panic!("both legal opponents must be reachable");
}

#[test]
fn a_ward_ability_stacks_above_the_random_fight() {
    let _rules = rules();
    let mut g = scenario(P);
    let source = put(&mut g, P, "Hill Giant", Hand);
    let ward = put(&mut g, Q, "Tolarian Terror", Battlefield);
    cast(&mut g, source, None);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(g.state.stack[0].targets[0].target, Target::Card(ward));
    assert_eq!(g.state.stack[1].source.unwrap().object, g.object_ref(ward));
}
