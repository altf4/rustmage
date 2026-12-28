use crate::support::*;
use rustmage_core::ability_world::CharacteristicWorld;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const HUMAN_MANA: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledKindAndSubtypeTapMana {
            kinds: 1,
            subtype: "Human",
            production: ManaProduction::SourceColors,
        }],
    }],
    ..CardRules::EMPTY
};
#[test]
fn a_human_with_no_other_activation_can_fund_a_white_spell_from_its_own_colors() {
    let _r = fixture_rules::activate(&[(Card::GrizzlyBears, &HUMAN_MANA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let grantor = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let recipient = put(&mut g, p, "Coppercoat Vanguard", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Coppercoat Vanguard", Zone::Battlefield);
    let kindred = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    assert!(g.object_view(kindred).has_subtype("Human"));
    assert!(!g.object_view(kindred).is_creature());
    for id in [grantor, kindred, enemy] {
        assert!(CharacteristicWorld::granted_mana(&g, id).is_empty());
    }
    let source = g.object_ref(grantor);
    let white = [1, 0, 0, 0, 0, 0];
    reject(
        &mut g,
        Action::TapGrantedMana {
            card: recipient,
            grantor: source,
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    let spell = put(&mut g, p, "Healer's Hawk", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(
        &mut g,
        Action::TapGrantedMana {
            card: recipient,
            grantor: source,
            production: white,
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(spell));
    assert!(g.object_view(recipient).tapped);
}
const RETURN: CardRules = CardRules {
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
            Instruction::ReturnTargets(ReturnSpec::YOUR_CONTROL),
            Instruction::GrantEntryResultPermanentAbility(SelfGrantedAbilityKind::ExileOnDeath),
        ],
    ),
    ..CardRules::EMPTY
};
const STRIP: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
    ),
    ..CardRules::EMPTY
};
#[test]
fn acquired_death_replacement_allows_bounce_and_can_be_removed_before_death() {
    let _r = fixture_rules::activate(&[
        (Card::Shock, &RETURN),
        (Card::from_name("Opt").unwrap(), &STRIP),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let creature = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let reanimate = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, reanimate, Some(Target::Card(creature)));
    settle(&mut g);
    let remove = put(&mut g, p, "Opt", Zone::Hand);
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    let mut stripped = g.clone();
    cast(&mut stripped, remove, Some(Target::Card(creature)));
    settle(&mut stripped);
    cast(&mut stripped, kill, Some(Target::Card(creature)));
    settle(&mut stripped);
    assert_eq!(stripped.object_view(creature).zone, Zone::Graveyard);
    let mut bounced = g.clone();
    cast(&mut bounced, bounce, Some(Target::Card(creature)));
    settle(&mut bounced);
    assert_eq!(bounced.object_view(creature).zone, Zone::Hand);
    cast(&mut bounced, creature, None);
    settle(&mut bounced);
    cast(&mut bounced, kill, Some(Target::Card(creature)));
    settle(&mut bounced);
    assert_eq!(bounced.object_view(creature).zone, Zone::Graveyard);
    cast(&mut g, kill, Some(Target::Card(creature)));
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Exile);
}
