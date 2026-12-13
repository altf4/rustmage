use super::{replay_observed_choice, support::*};
use rustmage_core::{
    cards::{Card, Counters, Keywords},
    engine::*,
};

const TREASURE: Card = Card::from_catalogue_id(5302);

#[test]
fn mandatory_additional_costs_filter_candidates_and_finish_before_the_public_draw_and_tokens() {
    const DEADLY_DISPUTE: Card = Card::from_catalogue_id(8515);
    const BOOTS_OF_SPEED: Card = Card::from_catalogue_id(8553);
    const HULKING_BUGBEAR: Card = Card::from_catalogue_id(8569);
    const UNEXPECTED_WINDFALL: Card = Card::from_catalogue_id(8584);
    for (identity, offering, zone, expected_treasure) in [
        (DEADLY_DISPUTE, BOOTS_OF_SPEED, Zone::Battlefield, 1),
        (DEADLY_DISPUTE, HULKING_BUGBEAR, Zone::Battlefield, 1),
        (UNEXPECTED_WINDFALL, Card::Forest, Zone::Hand, 2),
    ] {
        let player = Player::P1;
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, identity, Zone::Hand);
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let rival = spawn(
            &mut game,
            player.other(),
            HULKING_BUGBEAR,
            Zone::Battlefield,
        );
        reject(&mut game, Action::AnnounceCast { card: spell });
        let paid = spawn(&mut game, player, offering, zone);
        let paid_ref = game.object_ref(paid);
        let land_ref = game.object_ref(land);
        let rival_ref = game.object_ref(rival);
        act(&mut game, Action::AnnounceCast { card: spell });
        let choices = game.observe(player).additional_cost.unwrap();
        assert_eq!(choices.candidates, [paid_ref]);
        assert!(game.observe(player.other()).additional_cost.is_none());
        for invalid in [land_ref, rival_ref] {
            reject(&mut game, Action::ChooseAdditionalCost { object: invalid });
        }
        replay_observed_choice(&mut game, Action::ChooseAdditionalCost { object: paid_ref });
        pay(&mut game);
        let committed = game.observe(player);
        let spent = committed.objects.iter().find(|o| o.id == paid).unwrap();
        assert_eq!(spent.zone, Zone::Graveyard);
        assert_ne!(spent.reference, paid_ref);
        assert_eq!(committed.players[player.index()].cards_drawn_this_turn, 0);
        assert!(committed.objects.iter().all(|o| o.card != TREASURE));
        settle(&mut game);
        let resolved = game.observe(player.other());
        assert_eq!(resolved.players[player.index()].cards_drawn_this_turn, 2);
        assert_eq!(resolved.players[player.index()].hand_count, 2);
        assert_eq!(
            resolved
                .objects
                .iter()
                .filter(|o| o.zone == Zone::Battlefield
                    && o.controller == player
                    && o.card == TREASURE)
                .count(),
            expected_treasure
        );
    }
}

#[test]
fn treasure_mana_from_the_merchant_token_is_distinguished_from_an_ordinary_unit_on_entry() {
    const HIRED_HEXBLADE: Card = Card::from_catalogue_id(8530);
    const SKULLPORT_MERCHANT: Card = Card::from_catalogue_id(8541);
    const JADED_SELL_SWORD: Card = Card::from_catalogue_id(8572);
    for (entrant, color, generic) in [(HIRED_HEXBLADE, 2, 1), (JADED_SELL_SWORD, 3, 3)] {
        let player = Player::P0;
        let mut root = scenario(player);
        let merchant = spawn(&mut root, player, SKULLPORT_MERCHANT, Zone::Hand);
        cast(&mut root, merchant, None);
        settle(&mut root);
        let visible = root.observe(player.other());
        let treasure = visible
            .objects
            .iter()
            .find(|o| o.zone == Zone::Battlefield && o.card == TREASURE)
            .unwrap()
            .id;
        let card = spawn(&mut root, player, entrant, Zone::Hand);
        for from_treasure in [false, true] {
            let mut game = root.clone();
            let mut pool = [0; 6];
            pool[5] = generic;
            if !from_treasure {
                pool[color] = 1;
            }
            game.state.players[player.index()].mana = pool;
            if from_treasure {
                act(
                    &mut game,
                    Action::ActivateMana {
                        card: treasure,
                        ability: 0,
                        payment: [0; 6],
                        counter_payment: Counters::default(),
                        production: [0; 6],
                    },
                );
                let mut production = [0; 6];
                production[color] = 1;
                replay_observed_choice(&mut game, Action::ChooseMana { production });
            }
            cast(&mut game, card, None);
            let committed = game.observe(player.other());
            let cast = committed.stack.last().unwrap().cast.unwrap();
            assert_eq!(cast.treasure_mana_units, u64::from(from_treasure));
            settle(&mut game);
            let result = game.observe(player);
            let entered = result
                .objects
                .iter()
                .find(|o| o.id == card && o.zone == Zone::Battlefield)
                .unwrap();
            let paid_hexblade = entrant == HIRED_HEXBLADE && from_treasure;
            assert_eq!(
                result.players[player.index()].hand_count,
                usize::from(paid_hexblade)
            );
            assert_eq!(
                result.players[player.index()].life,
                if paid_hexblade { 19 } else { 20 }
            );
            if entrant == JADED_SELL_SWORD {
                assert_eq!(
                    entered.keywords.contains(Keywords::FIRST_STRIKE),
                    from_treasure
                );
                assert_eq!(entered.keywords.contains(Keywords::HASTE), from_treasure);
            }
        }
    }
}
