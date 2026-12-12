use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const MANA: [u32; 6] = [0, 0, 0, 0, 2, 0];
const GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::AttachmentLandMana(
        ManaProduction::Fixed(MANA),
    )],
}];
const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1 | 2,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    })),
    aura: Some(AuraSpec {
        kinds: 1 | 2,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: GROUP,
    extras: &CardExtras {
        static_ability_groups: GROUP,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[test]
fn opposing_aura_grants_its_enchanted_land_a_payment_ability_only_while_it_is_a_land() {
    let _r = fixture_rules::activate(&[(Card::from_name("Maze's Mantle").unwrap(), &AURA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Mountain", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut g, p.other(), "Maze's Mantle", Zone::Battlefield);
    let card = put(&mut g, p, "Bear Cub", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    let source = g.object_ref(aura);
    let tap = |card| Action::TapGrantedMana {
        card,
        grantor: source,
        production: MANA,
    };
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(bear));
    reject(&mut g, tap(bear));
    reject(&mut g, Action::AnnounceCast { card });
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(land));
    act(&mut g, Action::AnnounceCast { card });
    let saved = g.snapshot();
    let action = tap(land);
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(card));
    indexed.restore(&saved).unwrap();
    assert!(!indexed.object_view(land).tapped);
}

const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EquippedAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Attached,
            keywords: Keywords::TRAMPLE,
        }],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const TREASURE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::MakeTargetsTreasure],
    ),
    ..CardRules::EMPTY
};
#[test]
fn a_grant_to_the_equipped_attacker_follows_it_after_it_becomes_a_noncreature() {
    let _r = fixture_rules::activate(&[
        (Card::from_name("Swiftfoot Boots").unwrap(), &EQUIPMENT),
        (Card::from_name("Shock").unwrap(), &TREASURE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bearer = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let equip = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    g.state.objects[equip as usize].attached_to = Some(g.object_ref(bearer));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: bearer });
    act(&mut g, Action::FinishAttackers);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(bearer)));
    settle(&mut g);
    assert!(!g.is_creature(bearer));
    assert!(g.object_view(equip).attached_to.is_none());
    assert!(g.keywords(bearer).contains(Keywords::TRAMPLE));
}
