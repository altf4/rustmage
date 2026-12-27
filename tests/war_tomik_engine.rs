//! WAR's opponent-wide land restrictions, exercised on the shared rules paths.
use crate::support::*;
use rustmage as _;
use rustmage_core::PermanentType;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TOMIK_RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentLandTargetingProhibited],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentGraveyardLandPlaysProhibited],
        },
    ],
    ..CardRules::EMPTY
};

const PERMANENT_TYPES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardPermanentTypes],
    }],
    ..CardRules::EMPTY
};

const fn object_in(zone: TargetZone) -> TargetRule {
    TargetRule::Object {
        zone,
        kinds: 0,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }
}

const MIXED_TARGET: TargetRule = TargetRule::Union(&[
    object_in(TargetZone::Battlefield),
    object_in(TargetZone::Graveyard),
]);
const EXILE_RULES: CardRules = CardRules {
    effect: Effect::Spell(one(MIXED_TARGET), &[Instruction::Exile]),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn land_targeting_veto_uses_the_spells_controller_in_both_zones_and_retargeting() {
    let provider = named("Hill Giant");
    let exile = named("Shock");
    let _rules = fixture_rules::activate(&[(provider, &TOMIK_RULES), (exile, &EXILE_RULES)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(opponent);
        spawn(&mut game, player, provider, Zone::Battlefield);
        let permanent = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let modal = put(&mut game, opponent, "Tangled Florahedron", Zone::Graveyard);
        let lands = [player, opponent].map(|owner| {
            [
                put(&mut game, owner, "Forest", Zone::Battlefield),
                put(&mut game, owner, "Mountain", Zone::Graveyard),
            ]
        });
        let spell = spawn(&mut game, opponent, exile, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        for land in lands.iter().copied().flatten() {
            reject(&mut game, target(land));
        }
        assert!(game.legal_actions().contains(&target(modal)));
        act(&mut game, target(permanent));
        pay(&mut game);

        act(&mut game, Action::Pass);
        let change_targets = put(&mut game, player, "Bolt Bend", Zone::Hand);
        cast(&mut game, change_targets, Some(Target::Spell(spell)));
        pass_pair(&mut game);
        assert!(matches!(game.state.pending, Pending::Retarget { .. }));
        for land in lands.iter().copied().flatten() {
            reject(
                &mut game,
                Action::SetStackTarget {
                    index: 0,
                    target: Target::Card(land),
                },
            );
        }
        act(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(modal),
            },
        );
        act(&mut game, Action::FinishStackTargets);
        settle(&mut game);
        assert_eq!(game.object_view(modal).zone, Zone::Exile);
        assert_eq!(game.object_view(permanent).zone, Zone::Battlefield);

        let own_spell = spawn(&mut game, player, exile, Zone::Hand);
        if game.actor() != Some(player) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, own_spell, Some(Target::Card(lands[1][0])));
        settle(&mut game);
        assert_eq!(game.object_view(lands[1][0]).zone, Zone::Exile);
    }
}

#[test]
fn entering_land_targeting_prohibition_revalidates_an_announced_land_target() {
    let player = Player::P0;
    let provider_def = named("Hill Giant");
    let exile = named("Shock");
    let _rules = fixture_rules::activate(&[(provider_def, &TOMIK_RULES), (exile, &EXILE_RULES)]);
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let spell = spawn(&mut game, player, exile, Zone::Hand);
    let provider = spawn(&mut game, player.other(), provider_def, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(land)));
    act(&mut game, Action::Pass);
    cast(&mut game, provider, None);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn opponent_graveyard_land_plays_are_denied_for_ordinary_and_modal_land_faces() {
    let provider = named("Hill Giant");
    let types = named("Bear Cub");
    let _rules = fixture_rules::activate(&[(provider, &TOMIK_RULES), (types, &PERMANENT_TYPES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let restriction = spawn(&mut game, player.other(), provider, Zone::Battlefield);
        let permission = spawn(&mut game, player, types, Zone::Battlefield);
        put(&mut game, player, "Conduit of Worlds", Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        let modal = put(&mut game, player, "Tangled Florahedron", Zone::Graveyard);
        let hand_land = put(&mut game, player, "Island", Zone::Hand);
        let permission = game.object_ref(permission);
        let ordinary = Action::PlayLand { card: land };
        let granted = Action::PlayGraveyardPermanent {
            card: land,
            permission,
            permanent_type: PermanentType::Land,
        };
        let back = Action::PlayPermittedLandBack {
            object: game.object_ref(modal),
            permission: LandPlayPermission::GraveyardType { source: permission },
        };
        for action in [&ordinary, &granted, &back] {
            reject(&mut game, action.clone());
        }
        assert!(
            game.legal_actions()
                .contains(&Action::PlayLand { card: hand_land })
        );
        assert!(
            game.legal_actions()
                .contains(&Action::PlayGraveyardPermanent {
                    card: modal,
                    permission,
                    permanent_type: PermanentType::Creature,
                })
        );

        game.move_object(restriction, Zone::Graveyard);
        for action in [&ordinary, &granted, &back] {
            assert!(game.legal_actions().contains(action));
            let mut branch = game.clone();
            act(&mut branch, action.clone());
            let id = if *action == back { modal } else { land };
            assert_eq!(branch.object_view(id).zone, Zone::Battlefield);
            assert_ne!(branch.current_kinds(id) & 2, 0);
        }
    }
}
