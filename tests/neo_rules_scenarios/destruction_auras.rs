use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::zone_replacements::ZoneReplacementKind, engine::*};

const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 2,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    })),
    aura: Some(AuraSpec {
        kinds: 2,
        relation: 0,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::HASTE,
        },
    }),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::AddCardTypes(1),
                    creature_types: &["Spirit"],
                    colors: &[ChoiceColor::Red],
                    base: Some((3, 3)),
                }),
                StaticAbilityFragment::AttachmentKeywords(Keywords::HASTE),
            ],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SacrificeToProtectAttached],
        },
    ],
    ..CardRules::EMPTY
};
const DESTROY_ALL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyPermanentsExceptRemembered],
    ),
    ..CardRules::EMPTY
};
const SACRIFICE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[Instruction::SacrificeTarget { group: 0 }],
    ),
    ..CardRules::EMPTY
};

fn fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Mightstone's Animation").unwrap(), &AURA),
        (Card::Divination, &DESTROY_ALL),
        (Card::from_name("Duress").unwrap(), &SACRIFICE),
    ])
}

fn enchant(game: &mut Game, player: Player, land: CardId) -> CardId {
    let aura = put(game, player, "Mightstone's Animation", Zone::Hand);
    cast(game, aura, Some(Target::Card(land)));
    settle(game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(land))
    );
    aura
}

#[test]
fn simultaneous_destruction_sacrifices_the_aura_and_protects_its_land_through_cleanup() {
    let _fixture = fixture();
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let aura = enchant(&mut game, player, land);
        let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        assert!(game.object_view(land).is_creature());
        assert_eq!(stats(&game, land), (3, 3));
        assert!(game.object_view(land).keywords.contains(Keywords::HASTE));
        assert!(game.object_view(land).has_subtype("Forest"));
        assert!(game.object_view(land).has_subtype("Spirit"));
        assert_eq!(game.object_view(land).colors, 1 << ChoiceColor::Red.index());
        cast(&mut game, spell, None);
        settle(&mut game);
        assert!(game.on_battlefield(land));
        assert!(!game.is_creature(land));
        assert!(game.keywords(land).contains(Keywords::INDESTRUCTIBLE));
        assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(
            game.observe(player).players[player.index()].permanents_sacrificed_this_turn,
            1
        );
        game.finish_cleanup();
        assert!(!game.keywords(land).contains(Keywords::INDESTRUCTIBLE));
    }
}

#[test]
fn lethal_destruction_chooses_an_exact_aura_but_sacrifice_and_zero_toughness_bypass_both() {
    let _fixture = fixture();
    let player = Player::P1;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Mountain", Zone::Battlefield);
    let first = enchant(&mut game, player, land);
    let second = enchant(&mut game, player, land);
    let before_damage = game.snapshot();

    let sacrifice = put(&mut game, player, "Duress", Zone::Hand);
    cast(&mut game, sacrifice, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(player).players[player.index()].permanents_sacrificed_this_turn,
        1
    );

    game.restore(&before_damage).unwrap();
    game.set_counters(land, Counters::of(CounterKind::MinusOne, 3));
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(player).players[player.index()].permanents_sacrificed_this_turn,
        0
    );

    game.restore(&before_damage).unwrap();
    // Shields only prevent damage or effect-caused destruction.
    game.add_counter(land, CounterKind::Shield, 1);
    game.state.objects[land as usize].damage = 3;
    act(&mut game, Action::Pass);
    let choice = |source| Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::SacrificeAttachment { source },
    };
    let keep_first = choice(game.object_ref(second));
    let keep_second = choice(game.object_ref(first));
    let actions = game.legal_actions();
    assert!(actions.contains(&keep_second));
    reject(
        &mut game,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::DestructionShield,
        },
    );
    let saved = game.snapshot();
    let revision = game.revision();
    let index = actions
        .iter()
        .position(|action| *action == keep_first)
        .unwrap();
    let mut sibling = game.clone();
    act(&mut game, keep_first);
    sibling.apply_index(player, revision, index).unwrap();
    assert_eq!(game.snapshot(), sibling.snapshot());
    sibling.restore(&saved).unwrap();
    assert_eq!(
        sibling.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut sibling, keep_second);
    assert!(sibling.on_battlefield(second));
    assert!(!sibling.on_battlefield(first));
    assert!(game.on_battlefield(first));
    assert!(!game.on_battlefield(second));
    assert!(game.keywords(land).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(game.counter_count(land, CounterKind::Shield), 1);
}

#[test]
fn an_effect_can_use_a_shield_instead_and_a_blanked_aura_cannot_replace_destruction() {
    let _fixture = fixture();
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Mountain", Zone::Battlefield);
    let aura = enchant(&mut game, player, land);
    let kill = put(&mut game, player, "Murder", Zone::Hand);
    game.add_counter(land, CounterKind::Shield, 1);
    cast(&mut game, kill, Some(Target::Card(land)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseZoneReplacement {
                effect: ZoneReplacementKind::SacrificeAttachment {
                    source: game.object_ref(aura)
                }
            })
    );
    act(
        &mut game,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::DestructionShield,
        },
    );
    settle(&mut game);
    assert!(game.on_battlefield(aura));
    assert!(!game.keywords(land).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(game.counter_count(land, CounterKind::Shield), 0);

    let aura_ref = game.object_ref(aura);
    game.remove_abilities_exact(&[aura_ref], aura_ref, player, AnimationDuration::Permanent);
    let wipe = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, wipe, None);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(player).players[player.index()].permanents_sacrificed_this_turn,
        0
    );
}
