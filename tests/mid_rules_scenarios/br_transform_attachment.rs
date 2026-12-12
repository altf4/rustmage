use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const OTHER: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1 | 64,
    relation: 1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const FRONT: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(OTHER),
        program: &[Instruction::ReturnDepartedSourceTransformedAttachedToTargetPermanent],
    }],
    ..CardRules::EMPTY
};
const BACK: CardRules = CardRules {
    effect: Effect::Aura(one(OTHER)),
    aura: Some(AuraSpec {
        kinds: 1 | 64,
        relation: 1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    ..CardRules::EMPTY
};
#[test]
fn dying_creature_returns_as_an_aura_on_the_exact_opposing_permanent_under_the_trigger_controllers_control()
 {
    let front = Card::HillGiant;
    let back = Card::from_name("Blanchwood Armor").unwrap();
    let rules = fixture_rules::activate(&[(front, &FRONT), (back, &BACK)]);
    rules.pair_faces(front, back);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p.other(), front, Zone::Battlefield);
    g.record_control(g.object_ref(source), p, None);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.move_object(source, Zone::Graveyard);
    g.prepare_triggers();
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    let mut stale = g.clone();
    stale.move_object(source, Zone::Exile);
    stale.move_object(source, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
    let mut changed = g.clone();
    changed.record_control(changed.object_ref(opposing), p, None);
    settle(&mut changed);
    assert_eq!(changed.object_view(source).zone, Zone::Graveyard);
    settle(&mut g);
    let result = g.object_view(source);
    assert_eq!(
        (result.zone, result.card, result.controller, result.owner),
        (Zone::Battlefield, back, p, p.other())
    );
    assert_eq!(result.attached_to, Some(g.object_ref(opposing)));
}
