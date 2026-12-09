//! Command-zone origin permission with ordinary casting and land-play rules.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EMBLEM: Card = Card::from_catalogue_id(5338);
const EMBLEM_RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EmblemPlayPermanentFromGraveyard],
    }],
    ..CardRules::EMPTY
};

#[test]
fn command_emblem_requires_graveyard_ownership_and_ordinary_costs() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &EMBLEM_RULES)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let first = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    let another_land = put(&mut game, player, "Island", Zone::Graveyard);
    let sorcery = put(&mut game, player, "Divination", Zone::Graveyard);
    let other_creature = put(&mut game, opponent, "Bear Cub", Zone::Graveyard);
    let other_land = put(&mut game, opponent, "Forest", Zone::Graveyard);
    for card in [other_creature, other_land] {
        game.state.objects[card as usize].controller = player;
    }
    game.create_emblem(opponent, EMBLEM);
    reject(&mut game, Action::AnnounceCast { card: first });
    reject(&mut game, Action::PlayLand { card: land });

    let emblem = game.state.objects.len() as CardId;
    game.create_emblem(player, EMBLEM);
    let mut displaced = game.clone();
    displaced.state.objects[emblem as usize].zone = Zone::Exile;
    reject(&mut displaced, Action::AnnounceCast { card: first });
    reject(&mut displaced, Action::PlayLand { card: land });
    assert_eq!(game.object_view(emblem).zone, Zone::Command);
    reject(
        &mut game,
        Action::AnnounceCast {
            card: other_creature,
        },
    );
    reject(&mut game, Action::PlayLand { card: other_land });
    reject(&mut game, Action::AnnounceCast { card: sorcery });

    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, Action::AnnounceCast { card: first });
    let play_land = Action::PlayLand { card: land };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == play_land)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, play_land.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, play_land);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    reject(&mut game, Action::PlayLand { card: another_land });
    reject(&mut game, Action::AnnounceCast { card: first });

    game.state.players[player.index()].mana = [0, 0, 0, 0, 4, 0];
    for card in [first, second] {
        act(&mut game, Action::AnnounceCast { card });
        pay(&mut game);
        let receipt = game.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(
            (receipt.caster, receipt.origin, receipt.method),
            (player, Zone::Graveyard, CastMethod::Normal),
        );
        assert_eq!(receipt.payment.iter().sum::<u32>(), 2);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn command_emblem_filters_the_selected_face_and_preserves_flash_timing() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &EMBLEM_RULES)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    game.create_emblem(player, EMBLEM);
    let sailor = put(&mut game, player, "Spectral Sailor", Zone::Graveyard);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    let adventure = put(&mut game, player, "Questing Druid", Zone::Graveyard);
    let modal = put(&mut game, player, "Gwen Stacy", Zone::Graveyard);
    let transforming = put(&mut game, player, "Esper Origins", Zone::Graveyard);
    assert!(game.has_graveyard_cast_face(player, adventure, CastFace::Normal));
    assert!(!game.has_graveyard_cast_face(player, adventure, CastFace::Adventure));
    assert!(!game.has_graveyard_cast_face(player, transforming, CastFace::Normal));
    assert!(game.has_graveyard_cast_face(player, transforming, CastFace::Back));
    reject(&mut game, Action::AnnounceAdventure { card: adventure });
    reject(&mut game, Action::AnnounceCast { card: transforming });
    reject(&mut game, Action::AnnounceBack { card: transforming });

    let mut flash_window = game.clone();
    flash_window.state.active = opponent;
    flash_window.state.step = Step::End;
    reject(&mut flash_window, Action::PlayLand { card: land });
    reject(&mut flash_window, Action::AnnounceCast { card: adventure });
    act(&mut flash_window, Action::AnnounceCast { card: sailor });
    pay(&mut flash_window);
    settle(&mut flash_window);
    assert_eq!(flash_window.object_view(sailor).zone, Zone::Battlefield);

    let back = game.object_view(modal).card.back_face().unwrap();
    act(&mut game, Action::AnnounceBack { card: modal });
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (receipt.origin, receipt.method, receipt.face),
        (Zone::Graveyard, CastMethod::Normal, CastFace::Back)
    );
    assert_eq!(receipt.payment.iter().sum::<u32>(), 5);
    settle(&mut game);
    assert_eq!(game.object_view(modal).card, back);
    assert_eq!(game.object_view(modal).zone, Zone::Battlefield);
}
