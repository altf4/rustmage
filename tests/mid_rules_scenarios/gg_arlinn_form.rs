use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FORM: AnimationSpec = AnimationSpec {
    artifact: false,
    creature_types: AnimationCreatureTypes::Named(&["Werewolf"]),
    base: Some((5, 5)),
    keywords: Keywords::TRAMPLE
        .union(Keywords::INDESTRUCTIBLE)
        .union(Keywords::HASTE),
    duration: AnimationDuration::EndOfTurn,
};
const FORM_ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(0),
        ..ActivationCost::ZERO
    },
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    sorcery: true,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
    targets: TargetPlan::NONE,
    program: &[Instruction::ChangeForm {
        subject: Subject::Source,
        mode: AnimationTypeMode::ReplaceWithCreature,
        spec: &FORM,
        colors: None,
        base_size: None,
    }],
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        FORM_ABILITY,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            sorcery: false,
            program: &[Instruction::gain_life(1)],
            ..FORM_ABILITY
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn zero_loyalty_replaces_only_the_live_source_type_and_expires_after_combat() {
    let p = Player::P1;
    let printed = Card::from_name("Chandra, Flameshaper").unwrap();
    let _r = fixture_rules::activate(&[(printed, &WALKER)]);
    let mut g = scenario(p);
    let walker = put(&mut g, p, "Chandra, Flameshaper", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let before = g.counter_count(walker, CounterKind::Loyalty);
    let activate = |ability| Action::AnnounceActivate {
        card: walker,
        ability,
        counter_payment: Counters::default(),
    };
    act(&mut g, activate(0));
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    assert_eq!(g.object_view(walker).kinds, 64);
    assert_eq!(g.state.stack.len(), 1);
    let saved = g.snapshot();
    let incarnation = g.object_ref(walker);
    g.move_object(walker, Zone::Exile);
    g.move_object(walker, Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    assert_ne!(g.object_ref(walker), incarnation);
    settle(&mut g);
    assert_eq!(g.object_view(walker).kinds, 64);
    assert!(!g.object_view(walker).has_subtype("Werewolf"));
    g.restore(&saved).unwrap();
    settle(&mut g);
    let view = g.object_view(walker);
    assert_eq!(view.kinds, 1);
    assert!(view.has_subtype("Werewolf"));
    assert!(!view.has_subtype("Chandra"));
    assert_eq!(stats(&g, walker), (5, 5));
    assert!(g.keywords(walker).contains(FORM.keywords));
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), before);
    reject(&mut g, activate(0));
    act(&mut g, activate(1));
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    settle(&mut g);
    assert!(g.object_view(walker).tapped);
    assert_eq!(g.state.players[p.index()].life, 21);
    g.finish_cleanup();
    assert_eq!(g.object_view(walker).kinds, 64);
    assert!(g.object_view(walker).has_subtype("Chandra"));
    assert!(!g.object_view(walker).has_subtype("Werewolf"));
    assert!(!g.keywords(walker).intersects(FORM.keywords));
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), before);
}
