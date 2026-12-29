use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SHRINE_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchLibraryAndOrGraveyardToBattlefield(
            SearchFilter::Subtype("Shrine"),
        )],
    ),
    ..CardRules::EMPTY
};

const EXILE_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchLibraryAndGraveyardToExile(SearchFilter::KindsSharingColors {
                kinds: 4 | 8,
                colors: 1 << 3,
            }),
            Instruction::GrantExiled(ExileGrant::cast(ExileWindow::ThisTurn)),
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 6, 0, 0])),
        ],
    ),
    ..CardRules::EMPTY
};

fn begin_search(game: &mut Game, player: Player) {
    let spell = spawn(game, player, Card::Divination, Zone::Hand);
    cast(game, spell, None);
    for _ in 0..2 {
        act(game, Action::Pass);
    }
}

fn replay(game: &mut Game, action: Action) {
    let mut branch = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    branch
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(branch.snapshot(), game.snapshot());
}

#[test]
fn shrine_search_allows_any_mana_value_and_requires_public_matches() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SHRINE_SEARCH)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let shrine = put(
        &mut game,
        player,
        "Go-Shintai of Shared Purpose",
        Zone::Graveyard,
    );
    assert!(game.object_mana_value(shrine) > 0);
    let private = put(&mut game, player, "Bear Cub", Zone::Library);
    let library = game.state.players[player.index()].library.clone();
    begin_search(&mut game, player);
    let pending = game.snapshot();
    replay(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    assert_eq!(game.observe(player).zone_search.unwrap().minimum, 1);
    reject(&mut game, Action::FinishSearch);
    reject(&mut game, Action::ChooseSearch { card: private });
    let mut raw = game.clone();
    Game::take_choice_checks();
    raw.apply(player, Action::ChooseSearch { card: shrine })
        .unwrap();
    assert_eq!(Game::take_choice_checks(), 1);
    replay(&mut game, Action::ChooseSearch { card: shrine });
    assert_eq!(raw.snapshot(), game.snapshot());
    replay(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(shrine).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].library, library);

    game.restore(&pending).unwrap();
    replay(
        &mut game,
        Action::ChooseSearchZones {
            library: true,
            graveyard: false,
        },
    );
    assert_eq!(game.observe(player).zone_search.unwrap().minimum, 0);
    assert!(
        game.observe(player.other())
            .zone_search
            .unwrap()
            .cards
            .is_none()
    );
    replay(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(shrine).zone, Zone::Graveyard);
    assert_ne!(game.state.players[player.index()].library, library);
}

#[test]
fn both_zones_allow_duplicate_names_and_grant_only_exact_paid_casts() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &EXILE_SEARCH)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let library_hit = put(&mut game, player, "Shock", Zone::Library);
    let graveyard_hit = put(&mut game, player, "Shock", Zone::Graveyard);
    let offcolor = put(&mut game, player, "Opt", Zone::Library);
    let wrong_kind = put(&mut game, player, "Goblin Javelineer", Zone::Graveyard);
    let foreign = put(&mut game, opponent, "Shock", Zone::Graveyard);
    let unrelated = put(&mut game, player, "Shock", Zone::Exile);
    let library = game.state.players[player.index()].library.clone();
    begin_search(&mut game, player);
    let pending = game.snapshot();
    let mana = game.state.players[player.index()].mana[3];
    assert!(
        game.observe(player)
            .search_choice
            .unwrap()
            .include_graveyard
    );
    assert!(game.observe(opponent).search_choice.is_none());
    for card in [offcolor, wrong_kind, foreign, unrelated] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    for card in [library_hit, graveyard_hit] {
        replay(&mut game, Action::ChooseSearch { card });
    }
    replay(&mut game, Action::FinishSearch);
    assert_eq!(game.state.players[player.index()].mana[3], mana + 6);
    for card in [library_hit, graveyard_hit] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        assert!(
            game.observe(opponent)
                .objects
                .iter()
                .any(|object| object.id == card)
        );
        assert!(
            game.legal_actions()
                .contains(&Action::AnnounceExile { card })
        );
    }
    reject(&mut game, Action::AnnounceExile { card: unrelated });
    game.move_object(library_hit, Zone::Graveyard);
    game.move_object(library_hit, Zone::Exile);
    reject(&mut game, Action::AnnounceExile { card: library_hit });

    game.restore(&pending).unwrap();
    replay(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(graveyard_hit).zone, Zone::Graveyard);
    assert_eq!(game.object_view(library_hit).zone, Zone::Library);
    assert_ne!(game.state.players[player.index()].library, library);
    assert_eq!(game.state.players[player.index()].mana[3], mana + 6);
}
