use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesAttachedToCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::TapAttachmentEventRecipient],
    }],
    ..CardRules::EMPTY
};

#[test]
fn tap_attachment_recipient_follows_the_original_permanent_after_detachment_and_control_change() {
    let gear = Card::from_name("Swiftfoot Boots").unwrap();
    let _rules = fixture_rules::activate(&[(gear, &EQUIPMENT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let equipment = spawn(&mut g, p, gear, Zone::Battlefield);
    let original = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(equipment), g.object_ref(original)));
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    let mut blinked = g.clone();
    blinked.move_object(original, Zone::Hand);
    blinked.move_object(original, Zone::Battlefield);
    settle(&mut blinked);
    assert!(!blinked.object_view(original).tapped);
    let mut source_gone = g.clone();
    source_gone.move_object(equipment, Zone::Exile);
    settle(&mut source_gone);
    assert!(source_gone.object_view(original).tapped);
    assert!(g.attach_equipment(g.object_ref(equipment), g.object_ref(other)));
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 2);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(g.object_view(other).tapped);
    assert!(!g.object_view(original).tapped);
    g.change_controller(g.object_ref(original), p.other());
    let checkpoint = g.snapshot();
    let mut replay = g.clone();
    for _ in 0..2 {
        let rev = replay.revision();
        let i = replay
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        replay.apply_index(replay.actor().unwrap(), rev, i).unwrap();
        act(&mut g, Action::Pass);
    }
    assert!(g.object_view(original).tapped);
    assert_eq!(replay.snapshot(), g.snapshot());
    replay.restore(&checkpoint).unwrap();
    assert!(!replay.object_view(original).tapped);
}
