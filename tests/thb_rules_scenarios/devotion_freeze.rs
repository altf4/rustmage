//! Power-based X ceilings and the first uninterrupted source-tapped duration.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const LYRE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaySkipOwnUntap],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        targets: one(TargetRule::PowerAtMostX {
            base: &TargetRule::CREATURE,
            x: None,
        }),
        program: &[
            Instruction::ActivationX,
            Instruction::Tap(Subject::Targets),
            Instruction::PreventTargetControllerUntapWhileSourceTapped,
        ],
    }],
    ..CardRules::EMPTY
};

fn activate(source: CardId) -> Action {
    Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn power_bound_controls_funding_and_is_rechecked_before_tapping() {
    let artifact = Card::from_name("Swiftfoot Boots").unwrap();
    let _scope = fixture_rules::activate(&[(artifact, &LYRE)]);
    let mut g = scenario(P);
    let source = spawn(&mut g, P, artifact, Zone::Battlefield);
    let bear = put(&mut g, P.other(), "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.add_counter(bear, CounterKind::PlusOne, 1);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, activate(source));
    g.state.players[P.index()].mana[5] = 4;
    branch(&mut g, activate(source));
    assert_eq!(
        g.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 3,
            maximum: 4
        }]
    );
    reject(&mut g, Action::ChooseX { value: 2 });
    branch(&mut g, Action::ChooseX { value: 3 });
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(giant)
    }));
    aim(&mut g, Target::Card(bear));
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana[5], 1);
    let mut late = g.clone();
    late.add_counter(bear, CounterKind::PlusOne, 1);
    settle(&mut late);
    assert!(!late.object_view(bear).tapped);
    for before_resolution in [true, false] {
        let mut copy = g.clone();
        if !before_resolution {
            settle(&mut copy);
        }
        copy.untap_objects(&[source], untap_rules::UntapCause::Effect);
        copy.tap_objects_as(P, &[source]);
        settle(&mut copy);
        assert!(copy.object_view(bear).tapped);
        copy.untap_objects(&[bear], untap_rules::UntapCause::ControllerStep(P.other()));
        assert!(!copy.object_view(bear).tapped);
    }
    settle(&mut g);
    g.add_counter(bear, CounterKind::PlusOne, 1);
    g.untap_objects(&[bear], untap_rules::UntapCause::ControllerStep(P.other()));
    assert!(g.object_view(bear).tapped);
    g.untap_objects(&[bear], untap_rules::UntapCause::Effect);
    assert!(!g.object_view(bear).tapped);
    g.tap_objects_as(P, &[bear]);
    g.move_object(source, Zone::Exile);
    g.move_object(source, Zone::Battlefield);
    g.tap_objects_as(P, &[source]);
    g.untap_objects(&[bear], untap_rules::UntapCause::ControllerStep(P.other()));
    assert!(!g.object_view(bear).tapped);
}

#[test]
fn negative_power_and_an_already_tapped_recipient_both_allow_zero() {
    const NEGATIVE: CardRules = CardRules {
        effect: Effect::Creature(-1, 3),
        ..CardRules::EMPTY
    };
    let artifact = Card::from_name("Swiftfoot Boots").unwrap();
    let _scope = fixture_rules::activate(&[(artifact, &LYRE), (Card::HillGiant, &NEGATIVE)]);
    let mut g = scenario(P);
    let source = spawn(&mut g, P, artifact, Zone::Battlefield);
    let target = spawn(&mut g, P.other(), Card::HillGiant, Zone::Battlefield);
    g.tap_objects_as(P, &[target]);
    g.state.players[P.index()].mana = [0; 6];
    branch(&mut g, activate(source));
    branch(&mut g, Action::ChooseX { value: 0 });
    aim(&mut g, Target::Card(target));
    pay(&mut g);
    settle(&mut g);
    g.untap_objects(
        &[target],
        untap_rules::UntapCause::ControllerStep(P.other()),
    );
    assert!(g.object_view(target).tapped);
}
