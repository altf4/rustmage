use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const AURA: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: -2,
            toughness: -2,
        },
        keywords: Keywords::NONE,
    },
};
const AURA_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[
        StaticAbilityFragment::AttachmentStats(Stats {
            power: -2,
            toughness: -2,
        }),
        StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::AttachedPermanentHasSubtype("Vampire"),
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 4,
                    toughness: 4,
                },
                keywords: Keywords::NONE,
            },
        },
    ],
}];
const GIFT: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AURA),
    static_groups: AURA_GROUPS,
    extras: &CardExtras {
        aura: Some(AURA),
        static_ability_groups: AURA_GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const FILTER: BattlefieldFilter = BattlefieldFilter {
    kinds: 1,
    relation: 0,
    nonland: false,
    tapped: None,
    without: Keywords::NONE,
    subtype: None,
    max_mana: u32::MAX,
};
const GROW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowKeywordPermanentGroup {
            filters: &[FILTER],
            keywords: Keywords::FLYING
                .union(Keywords::DEATHTOUCH)
                .union(Keywords::LIFELINK),
            power: 1,
            toughness: 0,
        }],
    ),
    ..CardRules::EMPTY
};
const SCALES: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureCounterScaling {
        filter: CreatureFilter {
            relation: 1,
            other: false,
            subtype: None,
            keyword: Keywords::NONE,
            attacking: false,
            tokens: None,
            artifact: false,
        },
        kind: CounterKind::Oil,
        stats: Stats {
            power: -1,
            toughness: -1,
        },
    }],
}];
const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: SCALES,
    extras: &CardExtras {
        static_ability_groups: SCALES,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn attached_vampire_status_tracks_type_changes_and_removal_of_the_aura() {
    let aura = Card::from_name("Maze's Mantle").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &GIFT)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let host = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let attachment = spawn(&mut game, p, aura, Zone::Hand);
    cast(&mut game, attachment, Some(Target::Card(host)));
    settle(&mut game);
    assert_eq!(
        (
            game.object_view(host).power,
            game.object_view(host).toughness
        ),
        (1, 1)
    );
    game.add_characteristics_to(
        &[game.object_ref(host)],
        CharacteristicAddition {
            card_types: 0,
            creature_types: &["Vampire"],
            colors: 0,
            duration: AnimationDuration::EndOfTurn,
        },
    );
    assert_eq!(
        (
            game.object_view(host).power,
            game.object_view(host).toughness
        ),
        (5, 5)
    );
    let mut detached = game.clone();
    detached.move_object(attachment, Zone::Graveyard);
    assert_eq!(detached.object_view(host).power, 3);
    game.state.step = Step::End;
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(host).power, 1);
}

#[test]
fn a_union_of_live_keywords_grows_each_member_once_and_freezes_the_recipients() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &GROW)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let all = put(&mut game, p, "Vampire Nighthawk", Zone::Battlefield);
    let one = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let none = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, p.other(), "Vampire Nighthawk", Zone::Battlefield);
    game.grant_keyword_effects(&[one], game.object_ref(one), Keywords::LIFELINK);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    game.grant_keyword_effects(&[none], game.object_ref(none), Keywords::DEATHTOUCH);
    for (card, power) in [(all, 3), (one, 3), (none, 2), (other, 2)] {
        assert_eq!(game.object_view(card).power, power);
    }
}

#[test]
fn each_opposing_creature_scales_from_its_own_counter_total_and_live_provider() {
    let provider = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &PROVIDER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, provider, Zone::Battlefield);
    let first = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    game.add_counter(first, CounterKind::Oil, 1);
    game.add_counter(second, CounterKind::Oil, 2);
    game.add_counter(own, CounterKind::Oil, 2);
    for (card, power) in [(first, 2), (second, 1), (own, 3)] {
        assert_eq!(game.object_view(card).power, power);
    }
    let exact = game.object_ref(source);
    game.remove_abilities_exact(&[exact], exact, p, AnimationDuration::Permanent);
    for card in [first, second, own] {
        assert_eq!(game.object_view(card).power, 3);
    }
}
