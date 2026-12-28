use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RevealTopOpponentMayPayLifeOrHand { count: 3, life: 3 }],
    ),
    ..CardRules::EMPTY
};

fn open_offer(game: &mut Game, player: Player) {
    let spell = spawn(game, player, Card::Shock, Zone::Hand);
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_card(game: &mut Game, id: CardId) {
    act(
        game,
        Action::ChooseEffectObject {
            object: game.object_ref(id),
        },
    );
}

#[test]
fn public_library_payment_reveals_all_before_ordering_and_exiles_only_paid_cards_at_the_end() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &OFFER)]);
    for player in [Player::P0, Player::P1] {
        let payer = player.other();
        let mut game = scenario(player);
        game.state.players[payer.index()].life = 6;
        let hidden = put(&mut game, player, "Forest", Zone::Library);
        let first = put(&mut game, player, "Mountain", Zone::Library);
        let second = put(&mut game, player, "Llanowar Elves", Zone::Library);
        let third = put(&mut game, player, "Island", Zone::Library);
        let draws = game.state.players[player.index()].cards_drawn_this_turn;
        open_offer(&mut game, player);
        assert_eq!(game.actor(), Some(player));
        for viewer in [player, payer] {
            let observe = game.observe(viewer);
            let offer = observe.revealed_library_life.unwrap();
            assert_eq!(offer.life, 3);
            assert_eq!(
                offer.remaining.iter().map(|row| row.id).collect::<Vec<_>>(),
                [third, second, first]
            );
            assert!(offer.current.is_none());
            assert!(observe.objects.iter().all(|row| row.id != hidden));
        }
        let deeper = game.object_ref(hidden);
        reject(&mut game, Action::ChooseEffectObject { object: deeper });

        choose_card(&mut game, second);
        assert_eq!(game.actor(), Some(payer));
        assert_eq!(
            game.state.pending,
            Pending::ResolutionLife { player: payer }
        );
        assert_eq!(
            game.observe(payer)
                .revealed_library_life
                .unwrap()
                .current
                .unwrap()
                .id,
            second,
        );
        act(&mut game, Action::PayResolutionLife);
        assert_eq!(game.state.players[payer.index()].life, 3);
        assert_eq!(game.object_view(second).zone, Zone::Library);
        let paid = game.object_ref(second);
        reject(&mut game, Action::ChooseEffectObject { object: paid });

        choose_card(&mut game, first);
        act(&mut game, Action::DeclineResolutionLife);
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        assert!(
            game.observe(payer)
                .known_hand
                .contains(&game.object_ref(first))
        );
        assert_eq!(
            game.actor(),
            Some(payer),
            "the last card needs no ordering choice"
        );
        assert_eq!(game.object_view(second).zone, Zone::Library);
        act(&mut game, Action::PayResolutionLife);
        assert_eq!(game.state.players[payer.index()].life, 0);
        assert_eq!(game.object_view(second).zone, Zone::Exile);
        assert_eq!(game.object_view(third).zone, Zone::Exile);
        assert_eq!(game.top_library_card(player), Some(hidden));
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            draws
        );
        assert!(game.observe(player).revealed_library_life.is_none());
    }
}

#[test]
fn short_library_and_unaffordable_life_payment_continue_without_a_player_prompt() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &OFFER)]);
    let player = Player::P0;
    for remaining in [false, true] {
        let mut game = scenario(player);
        let base = game.state.players[player.index()].library.to_vec();
        for id in base {
            game.move_object(id, Zone::Graveyard);
        }
        let revealed = remaining.then(|| put(&mut game, player, "Island", Zone::Library));
        game.state.players[player.other().index()].life = 2;
        open_offer(&mut game, player);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(game.state.players[player.other().index()].life, 2);
        assert!(game.observe(player).revealed_library_life.is_none());
        if let Some(id) = revealed {
            assert_eq!(game.object_view(id).zone, Zone::Hand);
            assert!(
                game.observe(player.other())
                    .known_hand
                    .contains(&game.object_ref(id))
            );
        }
    }
}
