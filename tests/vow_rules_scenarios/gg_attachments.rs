use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const MANA: [u32; 6] = [0, 0, 0, 0, 2, 0];
const GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::attached_mana(
        2,
        ManaProduction::Fixed(MANA),
    )],
}];
const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::permanent(1 | 2, TargetRelation::Any))),
    aura: Some(AuraSpec {
        kinds: 1 | 2,
        relation: CastRelation::Any,
    }),
    static_groups: GROUP,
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
        program: &[
            Instruction::GrantKeywords {
                subject: Subject::Attached,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::grow(Subject::Attached, 2, 2),
        ],
    }],
    ..CardRules::EMPTY
};
const TREASURE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::MakeTargetsTreasure],
    ),
    ..CardRules::EMPTY
};
const ANIMATE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::permanent(ARTIFACT_KIND, TargetRelation::Any)),
        &[Instruction::AnimateNoncreatureTargets(AnimationSpec {
            base: Some((2, 2)),
            ..AnimationSpec::UNTIL_END_OF_TURN
        })],
    ),
    ..CardRules::EMPTY
};
#[test]
fn a_grant_to_the_equipped_attacker_follows_it_after_it_becomes_a_noncreature() {
    let _r = fixture_rules::activate(&[
        (Card::from_name("Swiftfoot Boots").unwrap(), &EQUIPMENT),
        (Card::from_name("Shock").unwrap(), &TREASURE),
        (Card::from_name("Opt").unwrap(), &ANIMATE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bearer = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let attacker = g.object_ref(bearer);
    let equip = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    g.state.objects[equip as usize].attached_to = Some(attacker);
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

    let animate = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, animate, Some(Target::Card(bearer)));
    settle(&mut g);
    let reanimated = g.object_view(bearer);
    assert_eq!(reanimated.reference, attacker);
    assert!(reanimated.is_creature());
    assert_eq!((reanimated.power, reanimated.toughness), (4, 4));
}
