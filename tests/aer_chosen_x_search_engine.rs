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
        &[Instruction::Search(SearchSpec {
            filter: SearchFilter::Artifact,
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
            assert!(game.legal_actions().contains(&Action::ChooseSearch { card: one }));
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
