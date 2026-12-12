use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PHASE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 3,
        }),
        &[Instruction::PhaseOutTargets],
    ),
    ..CardRules::EMPTY
};

#[test]
fn phasing_multiple_targets_rechecks_objects_and_preserves_indirect_attachments() {
    let _rules = fixture_rules::activate(&[(Card::GiantGrowth, &PHASE)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let own = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let stale = put(&mut root, p.other(), "Bear Cub", Zone::Battlefield);
    let equipment = put(&mut root, p.other(), "Short Bow", Zone::Battlefield);
    assert!(root.attach_equipment(root.object_ref(equipment), root.object_ref(own)));
    let spell = spawn(&mut root, p, Card::GiantGrowth, Zone::Hand);
    let mut empty = root.clone();
    announce(&mut empty, spell, &[]);
    settle(&mut empty);
    assert!(empty.on_battlefield(own));
    announce(
        &mut root,
        spell,
        &[
            Target::Card(own),
            Target::Card(foreign),
            Target::Card(stale),
        ],
    );
    root.move_object(stale, Zone::Exile);
    root.move_object(stale, Zone::Battlefield);
    act(&mut root, Action::Pass);
    let checkpoint = root.snapshot();
    let mut indexed = root.clone();
    let idx = root
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    indexed
        .apply_index(root.actor().unwrap(), root.revision(), idx)
        .unwrap();
    act(&mut root, Action::Pass);
    assert_eq!(root.snapshot(), indexed.snapshot());
    assert!(root.on_battlefield(stale));
    for obj in [own, foreign, equipment] {
        assert!(!root.on_battlefield(obj));
    }
    assert!(root.state.objects[equipment as usize].phased_out_indirectly);
    root.phase_in_for_untap(p.other());
    assert!(root.on_battlefield(foreign));
    assert!(!root.on_battlefield(own));
    assert!(!root.on_battlefield(equipment));
    root.phase_in_for_untap(p);
    assert!(root.on_battlefield(own));
    assert!(root.on_battlefield(equipment));
    assert_eq!(
        root.object_view(equipment).attached_to,
        Some(root.object_ref(own))
    );
    indexed.restore(&checkpoint).unwrap();
    assert!(indexed.on_battlefield(own) && indexed.on_battlefield(foreign));
}
