//! Graveyard movement and spell-origin prohibitions.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const JAILER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::GraveyardPermanentEntryProhibited,
            StaticAbilityFragment::NoncreatureGraveyardOrExileCastsProhibited,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_entry_prohibition_preserves_simultaneous_move_candidates() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &JAILER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let jailer = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let first = put(&mut game, player, "Hill Giant", Zone::Graveyard);
        let second = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        game.grant_graveyard_permission(player, game.object_ref(land), GraveyardCastKind::Play);
        reject(&mut game, Action::PlayLand { card: land });

        let before = [first, second].map(|card| game.object_ref(card));
        let rise = put(&mut game, player, "Rise of the Dark Realms", Zone::Hand);
        cast(&mut game, rise, None);
        settle(&mut game);
        for old in before {
            assert_eq!(game.object_view(old.card).zone, Zone::Graveyard);
            assert_eq!(game.object_ref(old.card), old);
        }

        let removal = put(&mut game, player, "Murder", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(jailer)));
        settle(&mut game);
        assert!(
            game.legal_actions()
                .contains(&Action::PlayLand { card: land })
        );
        let second_rise = put(&mut game, player, "Rise of the Dark Realms", Zone::Hand);
        game.state.players[player.index()].mana = [8; 6];
        cast(&mut game, second_rise, None);
        settle(&mut game);
        for old in before {
            let card = game.object_view(old.card);
            assert_eq!(card.zone, Zone::Battlefield);
            assert_eq!(card.controller, player);
            assert_ne!(card.reference, old);
        }
    }
}

#[test]
fn cast_origin_prohibition_preserves_creature_spells_and_play_permissions() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &JAILER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let jailer = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let flashback = put(&mut game, player, "Think Twice", Zone::Graveyard);
        let exiled = put(&mut game, player, "Shock", Zone::Exile);
        let allowed = put(&mut game, player, "Hill Giant", Zone::Exile);
        for card in [exiled, allowed] {
            game.grant_exile_play_permission(player, game.object_ref(card), false);
        }
        let flashback_action = Action::AnnounceFlashback { card: flashback };
        let exiled_action = Action::AnnounceExile { card: exiled };
        reject(&mut game, flashback_action.clone());
        reject(&mut game, exiled_action.clone());
        assert!(
            game.legal_actions()
                .contains(&Action::AnnounceExile { card: allowed })
        );

        let removal = put(&mut game, player, "Murder", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(jailer)));
        settle(&mut game);
        let legal = game.legal_actions();
        assert!(legal.contains(&flashback_action));
        assert!(legal.contains(&exiled_action));
    }
}
