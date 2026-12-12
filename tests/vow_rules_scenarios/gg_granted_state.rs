use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};
const REANIMATE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnTargetTappedAttacking,
            Instruction::GrantEntryResultTriggers(&[0]),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(
            &TriggerCondition::StateControllerLacksLegendarySubtype("Vampire"),
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileBattlefieldSource],
    }],
    ..CardRules::EMPTY
};
const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Ability), &[Instruction::Counter]),
    ..CardRules::EMPTY
};
fn pass(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn return_from_grave(g: &mut Game, p: Player, id: CardId) {
    let spell = put(g, p, "Shock", Zone::Hand);
    cast(g, spell, Some(Target::Card(id)));
    pass(g);
}
fn held_state(g: &Game, card: CardId) -> u64 {
    let triggers: Vec<_> = g
        .state
        .stack
        .iter()
        .filter(|item| {
            item.source.is_some_and(|s| s.id == card)
                && item.kind == StackKind::TriggeredAbility { ability: 0 }
        })
        .collect();
    assert_eq!(triggers.len(), 1);
    triggers[0].id
}
#[test]
fn granted_state_trigger_latches_retriggers_after_counter_and_never_rechecks_on_resolution() {
    let _r = fixture_rules::activate(&[
        (Card::Shock, &REANIMATE),
        (Card::from_name("Opt").unwrap(), &COUNTER),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.step = Step::Attackers;
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    return_from_grave(&mut g, p, bear);
    assert!(g.object_view(bear).tapped);
    assert!(g.state.attackers.iter().any(|slot| slot.card == bear));
    let original = held_state(&g, bear);
    let response = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, response, Some(Target::Stack(original)));
    pass(&mut g);
    let next = held_state(&g, bear);
    assert_ne!(next, original);
    let saved = g.snapshot();
    put(&mut g, p, "Vito, Fanatic of Aclazotz", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Exile);
    g.restore(&saved).unwrap();
    g.move_object(bear, Zone::Hand);
    g.move_object(bear, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
}
#[test]
fn granted_state_trigger_uses_current_controller_and_layer_six_ability_availability() {
    let _r = fixture_rules::activate(&[(Card::Shock, &REANIMATE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let legend = put(&mut g, p, "Vito, Fanatic of Aclazotz", Zone::Graveyard);
    return_from_grave(&mut g, p, legend);
    assert!(g.state.stack.is_empty());
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    return_from_grave(&mut g, p, bear);
    assert!(g.state.stack.is_empty());
    let aura = put(&mut g, p, "Witness Protection", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bear)));
    settle(&mut g);
    g.record_control(g.object_ref(bear), p.other(), None);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.move_object(aura, Zone::Hand);
    g.prepare_triggers();
    held_state(&g, bear);
    assert_eq!(g.state.stack.last().unwrap().controller, p.other());
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Exile);
    assert!(g.on_battlefield(legend));
}
