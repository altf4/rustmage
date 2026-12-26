use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PlayFromLibraryTopForLife],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn a_live_provider_offers_private_life_casts_and_ordinary_land_plays() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &PROVIDER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let hidden = put(&mut game, player, "Hill Giant", Zone::Library);
        let land = put(&mut game, player, "Forest", Zone::Library);
        let creature = put(&mut game, player, "Bear Cub", Zone::Library);
        let source = spawn(&mut game, player, provider, Zone::Battlefield);
        game.state.players[player.index()].mana = [0; 6];
        let alternative = Action::AnnounceLibraryLife {
            card: creature,
            face: CastFace::Normal,
            flash_surcharge: false,
        };
        let visible = |game: &Game, viewer: Player| {
            game.observe(viewer).known_library_top[player.index()].map(|row| row.object)
        };
        assert_eq!(visible(&game, player), Some(game.object_ref(creature)));
        assert_eq!(visible(&game, player.other()), None);
        assert!(game.legal_actions().contains(&alternative));
        reject(&mut game, Action::AnnounceCast { card: creature });

        let mut removed = game.clone();
        removed.move_object(source, Zone::Graveyard);
        reject(&mut removed, alternative.clone());
        assert_eq!(visible(&removed, player), None);
        let mut too_little_life = game.clone();
        too_little_life.state.players[player.index()].life = 1;
        reject(&mut too_little_life, alternative.clone());

        let before = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &alternative)
            .unwrap();
        let mut branch = game.clone();
        branch
            .apply_index(player, branch.revision(), index)
            .unwrap();
        act(&mut game, alternative);
        assert_eq!(branch.snapshot(), game.snapshot());
        for _ in 0..8 {
            match game.state.pending {
                Pending::Priority => break,
                Pending::CastCosts { .. } => choose(&mut game, |action| {
                    matches!(action, Action::ChooseCastCost { .. })
                }),
                Pending::PayCosts { .. } => pay(&mut game),
                ref pending => panic!("unexpected cast choice {pending:?}"),
            }
        }
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
        assert_eq!(game.state.players[player.index()].life, 18);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        assert_eq!(game.top_library_card(player), Some(land));
        assert_eq!(game.actor(), Some(player));
        assert!(!game.state.land_played);
        assert!(game.can_play_static_land(player, land));
        assert!(
            game.legal_actions()
                .contains(&Action::PlayLand { card: land }),
            "step {:?}",
            game.state.step
        );
        act(&mut game, Action::PlayLand { card: land });
        assert_eq!(game.object_view(land).zone, Zone::Battlefield);
        assert_eq!(visible(&game, player), Some(game.object_ref(hidden)));
        assert_eq!(visible(&game, player.other()), None);
        branch.restore(&before).unwrap();
        assert_eq!(branch.snapshot(), before);
    }
}
