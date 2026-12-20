use crate::eld::branch;
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CHILL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtCombatDamageToCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::TapEventObjectAndSkipNextUntap],
    }],
    ..CardRules::EMPTY
};
const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedDealtCombatDamageToCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn combat_hits_group_by_creature_and_freeze_follows_only_the_original_incarnation() {
    let boot = Card::from_name("Swiftfoot Boots").unwrap();
    let _guard = fixture_rules::activate(&[(Card::GrizzlyBears, &CHILL), (boot, &EQUIPMENT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let dealer = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let gear = spawn(&mut g, p, boot, Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(dealer)));
    let [one, two, missed] =
        [0, 1, 2].map(|_| put(&mut g, p.other(), "Hill Giant", Zone::Battlefield));
    g.grant_keyword_effects(&[one], g.object_ref(one), Keywords::HEXPROOF);
    let damage = [
        (Target::Card(one), true),
        (Target::Card(one), true),
        (Target::Card(two), true),
        (Target::Card(missed), false),
        (Target::Player(p.other()), true),
    ]
    .map(|(target, combat)| DamageEvent {
        source: g.damage_source(dealer),
        target,
        amount: 1,
        combat,
        preventable: true,
    });
    g.apply_damage_batch(&damage);
    g.state_based_actions();
    g.prepare_triggers();
    assert_eq!(g.state.ordering_triggers.len(), 4);
    for row in &g.state.ordering_triggers {
        let receipt = row.creature_combat_event.as_ref().unwrap();
        assert_eq!(receipt.dealer, g.object_ref(dealer));
        let target = row.event_object.as_ref().unwrap().object;
        assert!(target == g.object_ref(one) || target == g.object_ref(two));
        assert_eq!(receipt.amount, if target.card == one { 2 } else { 1 });
    }
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        let id = g.state.ordering_triggers[0].id;
        branch(&mut g, Action::PutTrigger { id });
    }
    g.move_object(gear, Zone::Graveyard);
    g.move_object(dealer, Zone::Graveyard);
    g.move_object(two, Zone::Exile);
    g.move_object(two, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    let tapped = |g: &Game| [one, two, missed].map(|id| g.object_view(id).tapped);
    assert_eq!(tapped(&g), [true, false, false]);
    g.state.active = p.other();
    g.untap_active_player();
    assert_eq!(tapped(&g), [true, false, false]);
    g.untap_active_player();
    assert_eq!(tapped(&g), [false, false, false]);
}
