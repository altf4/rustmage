//! Draw only for the cards actually exiled from the opponent's hand by this search.
use crate::support::*;
use rustmage::{Card, CardName};
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[
            Instruction::ChooseCardName { nonland: false },
            Instruction::ExileTargetNamedCardsAndReplaceHand { maximum: 4 },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn bounded_named_search_compensates_only_the_selected_hand_exiles() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &SEARCH)]);
    let player = Player::P1;
    let owner = player.other();
    let mut game = scenario(player);
    let land = [
        Zone::Hand,
        Zone::Library,
        Zone::Graveyard,
        Zone::Hand,
        Zone::Hand,
    ]
    .map(|zone| spawn(&mut game, owner, Card::Plains, zone));
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(owner)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name("Plains").unwrap()),
        },
    );
    assert!(
        game.observe(player)
            .effect_choice
            .unwrap()
            .inspected_cards
            .is_some()
    );
    assert!(game.observe(owner).effect_choice.is_none());
    for id in &land[..3] {
        let object = game.object_ref(*id);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    let saved = game.snapshot();
    let fourth = Action::SelectResolutionExile {
        object: game.object_ref(land[3]),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &fourth)
        .unwrap();
    let mut branch = game.clone();
    branch
        .apply_index(player, branch.revision(), index)
        .unwrap();
    act(&mut game, fourth);
    assert_eq!(game.snapshot(), branch.snapshot());
    assert_eq!(game.state.players[owner.index()].cards_drawn_this_turn, 2);
    assert!(
        land[..4]
            .iter()
            .all(|id| game.object_view(*id).zone == Zone::Exile)
    );
    assert_eq!(game.object_view(land[4]).zone, Zone::Hand);

    branch.restore(&saved).unwrap();
    act(&mut branch, Action::FinishSearch);
    assert_eq!(branch.state.players[owner.index()].cards_drawn_this_turn, 1);
    assert_eq!(branch.object_view(land[3]).zone, Zone::Hand);
    assert_eq!(game.object_view(land[3]).zone, Zone::Exile);
}
