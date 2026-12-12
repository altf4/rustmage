//! A separately offered alternative cost accepts only Treasure-produced mana.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TREASURE: Card = Card::from_catalogue_id(5302);
const RED: Mana = [0, 0, 0, 1, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const ALTERNATIVE: ManaCost = ManaCost {
    colored: [0, 0, 0, 1, 1, 0],
    generic: 0,
};
const CAST_FOR_TREASURE: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfTreasureManaAlternative(
            ALTERNATIVE,
        )],
    }],
    ..CardRules::EMPTY
};

fn alternative(game: &Game, card: CardId) -> Action {
    Action::AnnounceCastWithTreasureAlternative {
        object: game.object_ref(card),
        face: CastFace::Normal,
        cost: ALTERNATIVE,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}

fn treasure_mana(game: &mut Game, treasure: CardId, mana: Mana) {
    choose(game, |action| {
        matches!(action, Action::ActivateMana {
        card, production, ..
    } if *card == treasure && *production == mana)
    });
}

#[test]
fn normal_payment_is_unrestricted_but_the_alternative_spends_only_its_lots() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CAST_FOR_TREASURE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Hill Giant", Zone::Hand);
        let proposed = alternative(&game, spell);
        reject(&mut game, proposed.clone());
        let first = spawn(&mut game, player, TREASURE, Zone::Battlefield);
        reject(&mut game, proposed.clone());
        let mut ordinary = game.clone();
        cast(&mut ordinary, spell, None);
        assert!(
            !ordinary
                .state
                .stack
                .last()
                .unwrap()
                .cast
                .unwrap()
                .treasure_mana_only
        );
        settle(&mut ordinary);
        assert_eq!(ordinary.object_view(first).zone, Zone::Battlefield);

        let second = spawn(&mut game, player, TREASURE, Zone::Battlefield);
        let base = game.state.players[player.index()].mana;
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|action| *action == proposed)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, proposed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.mana_payment_domain().is_none());
        let payment = Action::PayCosts {
            payment: ALTERNATIVE.colored,
        };
        reject(&mut game, payment.clone());
        treasure_mana(&mut game, first, RED);
        assert!(game.mana_payment_domain().is_none());
        reject(&mut game, payment.clone());
        treasure_mana(&mut game, second, GREEN);
        let domain = game.mana_payment_domain().unwrap();
        assert_eq!(domain.available, ALTERNATIVE.colored);
        assert_eq!(domain.required, ALTERNATIVE.colored);
        act(&mut game, payment);
        assert!(!matches!(game.state.pending, Pending::ManaLotSpend { .. }));
        assert_eq!(game.state.players[player.index()].mana, base);
        let cast = game.state.stack.last().unwrap().cast.unwrap();
        assert!(cast.treasure_mana_only && cast.treasure_mana_spent);
        assert_eq!(cast.payment, ALTERNATIVE.colored);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.object_view(first).zone, Zone::Battlefield);
        assert_eq!(indexed.object_view(second).zone, Zone::Battlefield);
        assert_eq!(indexed.object_view(spell).zone, Zone::Hand);
    }
}

#[test]
fn the_same_restriction_applies_to_a_tax_on_an_independent_exile_cast() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CAST_FOR_TREASURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Hill Giant", Zone::Exile);
    game.grant_exile_play_permission(player, game.object_ref(spell), false);
    put(
        &mut game,
        player.other(),
        "Aven Interrupter",
        Zone::Battlefield,
    );
    let proposed = alternative(&game, spell);
    let first = spawn(&mut game, player, TREASURE, Zone::Battlefield);
    let second = spawn(&mut game, player, TREASURE, Zone::Battlefield);
    let third = spawn(&mut game, player, TREASURE, Zone::Battlefield);
    reject(&mut game, proposed.clone());
    let fourth = put(&mut game, player, "Buried Treasure", Zone::Battlefield);
    assert!(game.object_view(fourth).has_subtype("Treasure"));
    assert!(!game.object_view(fourth).is_token());
    let base = game.state.players[player.index()].mana;
    act(&mut game, proposed);
    for (id, mana) in [
        (first, RED),
        (second, GREEN),
        (third, WHITE),
        (fourth, WHITE),
    ] {
        treasure_mana(&mut game, id, mana);
    }
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.required, ALTERNATIVE.colored);
    assert_eq!(domain.generic, 2);
    assert_eq!(domain.available, [2, 0, 0, 1, 1, 0]);
    reject(
        &mut game,
        Action::PayCosts {
            payment: [0, 2, 0, 1, 1, 0],
        },
    );
    act(
        &mut game,
        Action::PayCosts {
            payment: [2, 0, 0, 1, 1, 0],
        },
    );
    assert_eq!(game.state.players[player.index()].mana, base);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
}
