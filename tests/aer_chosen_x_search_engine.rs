//! The paid X filters a private artifact search without changing its event.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const ARTIFACT_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchKindsUpToChosenX(SearchSpec {
            filter: SearchFilter::Kinds(16),
            maximum: 1,
            destination: SearchDestination::Battlefield,
            tapped: false,
            reveal: false,
        })],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        has_improvise: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn spell() -> Card {
    Card::from_name("Pull from Tomorrow").unwrap()
}

fn start_search(game: &mut Game, player: Player, x: u32) {
    let card = spawn(game, player, spell(), Zone::Hand);
    let blue = [0, 2, 0, 0, 0, 0];
    game.state.players[player.index()].mana = blue;
    let helpers: Vec<_> = (0..x)
        .map(|_| put(game, player, "Ornithopter", Zone::Battlefield))
        .collect();
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseX { value: x });
    if !helpers.is_empty() {
        reject(game, Action::PayCosts { payment: blue });
        act(game, Action::BeginImprovise);
        for &helper in &helpers {
            let object = game.object_ref(helper);
            act(game, Action::ChooseImproviser { object });
        }
    }
    act(game, Action::PayCosts { payment: blue });
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert!(helpers.iter().all(|&id| game.object_view(id).tapped));
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn a_paid_x_search_uses_the_announced_artifact_mana_value_ceiling() {
    let _fixture = fixture_rules::activate(&[(spell(), &ARTIFACT_SEARCH)]);
    for (player, x) in [(Player::P0, 0), (Player::P1, 2)] {
        let mut game = scenario(player);
        let zero = put(&mut game, player, "Ornithopter", Zone::Library);
        let one = put(&mut game, player, "Springleaf Drum", Zone::Library);
        let two = put(&mut game, player, "Mind Stone", Zone::Library);
        let above = put(&mut game, player, "Network Terminal", Zone::Library);
        let nonartifact = put(&mut game, player, "Forest", Zone::Library);

        start_search(&mut game, player, x);
        assert_eq!(game.actor(), Some(player));
        assert!(game.observe(player.other()).search_choice.is_none());
        reject(&mut game, Action::ChooseSearch { card: nonartifact });
        reject(&mut game, Action::ChooseSearch { card: above });
        let selected = if x == 0 {
            reject(&mut game, Action::ChooseSearch { card: one });
            reject(&mut game, Action::ChooseSearch { card: two });
            zero
        } else {
            assert!(
                game.legal_actions()
                    .contains(&Action::ChooseSearch { card: one })
            );
            two
        };
        let before = game.object_ref(selected);
        act(&mut game, Action::ChooseSearch { card: selected });
        act(&mut game, Action::FinishSearch);
        settle(&mut game);
        assert_eq!(game.object_view(selected).zone, Zone::Battlefield);
        assert_ne!(game.object_ref(selected), before);
        assert!(!game.object_view(selected).tapped);
        assert_eq!(game.object_view(above).zone, Zone::Library);
    }
}

#[test]
fn the_chosen_x_search_keeps_the_four_card_window_private_and_shuffles_the_full_library() {
    let _fixture = fixture_rules::activate(&[(spell(), &ARTIFACT_SEARCH)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, opponent, "Aven Mindcensor", Zone::Battlefield);
    let outside = put(&mut game, player, "Ornithopter", Zone::Library);
    let land = put(&mut game, player, "Forest", Zone::Library);
    let another_land = put(&mut game, player, "Island", Zone::Library);
    let above = put(&mut game, player, "Network Terminal", Zone::Library);
    let inside = put(&mut game, player, "Mind Stone", Zone::Library);
    let library = game.state.players[player.index()].library.to_vec();
    let rng = game.state.rng;

    start_search(&mut game, player, 2);
    let view = game.observe(player).search_choice.unwrap();
    assert_eq!(
        view.cards
            .iter()
            .map(|card| card.reference.card)
            .collect::<Vec<_>>(),
        [land, another_land, above, inside],
    );
    assert_eq!(
        view.filter,
        SearchFilter::KindsManaValue {
            kinds: 16,
            minimum: 0,
            maximum: 2,
        }
    );
    assert!(game.observe(opponent).search_choice.is_none());
    assert!(game.observe(opponent).zone_reveals.is_empty());
    reject(&mut game, Action::ChooseSearch { card: outside });
    reject(&mut game, Action::ChooseSearch { card: above });
    let checkpoint = game.snapshot();
    let pick = Action::ChooseSearch { card: inside };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == pick)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, pick);
    assert_eq!(game.snapshot(), indexed.snapshot());
    act(&mut game, Action::FinishSearch);
    settle(&mut game);

    let mut expected = library[..library.len() - 1].to_vec();
    let mut expected_rng = rng;
    expected_rng.shuffle(&mut expected);
    assert_eq!(&game.state.players[player.index()].library[..], &expected);
    assert_eq!(game.state.rng, expected_rng);
    assert_eq!(game.object_view(inside).zone, Zone::Battlefield);
    assert_eq!(game.object_view(outside).zone, Zone::Library);

    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
    act(&mut indexed, Action::FinishSearch);
    settle(&mut indexed);
    let mut expected = library;
    let mut expected_rng = rng;
    expected_rng.shuffle(&mut expected);
    assert_eq!(
        &indexed.state.players[player.index()].library[..],
        &expected
    );
    assert_eq!(indexed.state.rng, expected_rng);
    assert_eq!(indexed.object_view(inside).zone, Zone::Library);
}

#[test]
fn a_prohibited_chosen_x_search_has_no_offer_and_still_shuffles() {
    let _fixture = fixture_rules::activate(&[(spell(), &ARTIFACT_SEARCH)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let ashiok = put(
        &mut game,
        player.other(),
        "Ashiok, Dream Render",
        Zone::Battlefield,
    );
    game.add_counter(ashiok, CounterKind::Loyalty, 5);
    let artifact = put(&mut game, player, "Ornithopter", Zone::Library);
    let mut expected = game.state.players[player.index()].library.to_vec();
    let mut expected_rng = game.state.rng;
    expected_rng.shuffle(&mut expected);

    start_search(&mut game, player, 0);
    settle(&mut game);
    assert_eq!(game.object_view(ashiok).zone, Zone::Battlefield);
    assert!(game.observe(player).search_choice.is_none());
    assert_eq!(game.object_view(artifact).zone, Zone::Library);
    assert_eq!(&game.state.players[player.index()].library[..], &expected);
    assert_eq!(game.state.rng, expected_rng);
}
