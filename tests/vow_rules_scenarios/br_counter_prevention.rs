use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const PREVENT: ReplacementSpec = ReplacementSpec::PreventSelfDamageRemovingCounters {
    kind: CounterKind::PlusOne,
    ability: 0,
};
const REFLECTOR: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[PREVENT],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        program: &[Instruction::DamageScaled(
            AmountValue::CountersRemovedByPrevention,
        )],
    }],
    ..CardRules::EMPTY
};
fn target(game: &mut Game, player: Player) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    settle(game);
}
#[test]
fn simultaneous_sources_exhaust_the_counter_pool_once_and_the_departed_creature_deals_the_actual_amount()
 {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REFLECTOR)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(source, CounterKind::PlusOne, 3);
    let hits = ["Bear Cub", "Grizzly Bears"].map(|name| {
        let dealer = put(&mut game, p, name, Zone::Battlefield);
        DamageEvent {
            source: game.damage_source(dealer),
            target: Target::Card(source),
            amount: 4,
            combat: true,
            preventable: true,
        }
    });
    game.apply_damage_batch(&hits);
    game.advance_replacements(false);
    while matches!(game.state.pending, Pending::Replacement { .. }) {
        choose(&mut game, |a| {
            matches!(
                a,
                Action::ChooseDamageEvent { .. } | Action::ChooseReplacement { .. }
            )
        });
    }
    game.state_based_actions();
    game.prepare_triggers();
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.actor(), Some(p.other()));
    target(&mut game, p);
    assert_eq!(game.state.players[p.index()].life, 17);
    assert!(game.state.stack.is_empty());
}
#[test]
fn other_prevention_can_win_and_unpreventable_damage_still_removes_counters() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REFLECTOR)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let source = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    root.add_counter(source, CounterKind::PlusOne, 6);
    let shock = put(&mut root, p, "Shock", Zone::Hand);
    let mut shield = root.clone();
    shield.add_counter(source, CounterKind::Shield, 1);
    cast(&mut shield, shock, Some(Target::Card(source)));
    act(&mut shield, Action::Pass);
    act(&mut shield, Action::Pass);
    let object = shield.object_ref(source);
    act(
        &mut shield,
        Action::ChooseDamagePrevention {
            source: object,
            prevention: DamagePreventionKind::ShieldCounter,
        },
    );
    settle(&mut shield);
    assert_eq!(shield.counter_count(source, CounterKind::PlusOne), 6);
    assert_eq!(shield.object_view(source).damage, 0);
    assert_eq!(shield.state.players[p.index()].life, 20);

    root.state.damage_prevention_prohibited = true;
    cast(&mut root, shock, Some(Target::Card(source)));
    act(&mut root, Action::Pass);
    act(&mut root, Action::Pass);
    assert_eq!(root.counter_count(source, CounterKind::PlusOne), 4);
    assert_eq!(root.object_view(source).damage, 2);
    let saved = root.snapshot();
    target(&mut root, p);
    assert_eq!(root.state.players[p.index()].life, 18);
    root.restore(&saved).unwrap();
    target(&mut root, p.other());
    assert_eq!(root.state.players[p.other().index()].life, 18);
}
