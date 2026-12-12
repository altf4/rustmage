//! A library permission belongs to the Equipment's controller and an Aura can unattach its bearer.
use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const CHIP: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &ActivatedAbility::reconfigure(ManaCost::ZERO),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PlayFromLibraryTopWhileAttachedToCreature],
        },
    ],
    ..CardRules::EMPTY
};
const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1 | 16 | 64,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    })),
    aura: Some(AuraSpec {
        kinds: 1 | 16 | 64,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::TapAttached,
            Instruction::UnattachEnchantedEquipment,
        ],
    }],
    ..CardRules::EMPTY
};
fn fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Goldvein Pick").unwrap(), &CHIP),
        (Card::from_name("Pacifism").unwrap(), &AURA),
    ])
}
fn to_trigger(g: &mut Game) {
    for _ in 0..12 {
        if g.state
            .stack
            .last()
            .is_some_and(|item| matches!(item.kind, StackKind::TriggeredAbility { .. }))
            && g.state.pending == Pending::Priority
        {
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("expected Aura ETB");
}
#[test]
fn opponent_controls_the_bearer_but_chip_controller_sees_and_plays_the_top() {
    let _rules = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    let chip = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let bearer = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let deeper = put(&mut g, p, "Forest", Zone::Library);
    let land = put(&mut g, p, "Island", Zone::Library);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let second = put(&mut g, p, "Bear Cub", Zone::Library);
    assert_eq!(g.visible_library_top(p, p), Some(g.object_ref(second)));
    assert_eq!(g.visible_library_top(p.other(), p), None);
    reject(&mut g, Action::AnnounceCast { card: second });
    assert!(g.attach_equipment(g.object_ref(chip), g.object_ref(bearer)));
    let checkpoint = g.snapshot();
    let cast_top = Action::AnnounceCast { card: second };
    let action_index = g
        .legal_actions()
        .iter()
        .position(|a| *a == cast_top)
        .unwrap();
    let revision = g.revision();
    let mut branch = g.clone();
    branch.apply_index(p, revision, action_index).unwrap();
    act(&mut g, cast_top);
    assert_eq!(g.snapshot(), branch.snapshot());
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(second));
    cast(&mut g, creature, None);
    settle(&mut g);
    act(&mut g, Action::PlayLand { card: land });
    reject(&mut g, Action::PlayLand { card: deeper });
    branch.restore(&checkpoint).unwrap();
    assert_eq!(
        branch.apply_index(p, revision, action_index),
        Err(Error::StaleRevision)
    );
    assert!(branch.unattach(branch.object_ref(chip)));
    reject(&mut branch, Action::AnnounceCast { card: second });
    assert_eq!(
        branch.visible_library_top(p, p),
        Some(branch.object_ref(second))
    );
}
#[test]
fn an_enchantments_enter_trigger_unattaches_the_exact_equipment_after_its_aura_leaves() {
    let _rules = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    let chip = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let bearer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(chip), g.object_ref(bearer)));
    let aura = put(&mut g, p.other(), "Pacifism", Zone::Hand);
    act(&mut g, Action::Pass);
    g.state.active = p.other();
    g.state.priority = p.other();
    cast(&mut g, aura, Some(Target::Card(chip)));
    to_trigger(&mut g);
    let mut stale = g.clone();
    stale.move_object(chip, Zone::Exile);
    stale.move_object(chip, Zone::Battlefield);
    assert!(stale.attach_equipment(stale.object_ref(chip), stale.object_ref(bearer)));
    settle(&mut stale);
    assert_eq!(
        stale.object_view(chip).attached_to,
        Some(stale.object_ref(bearer))
    );
    g.move_object(aura, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(chip).attached_to, None);
    assert!(g.object_view(chip).tapped);
    assert!(!g.object_view(bearer).tapped);
}
