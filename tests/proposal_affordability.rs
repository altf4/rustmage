//! Exact admission and the optional helper must agree on payable costs. A legal
//! payment can still need a source choice that the automatic policy leaves to us.
use crate::support::*;
use rustmage::{Card, Mana};
use rustmage_core::engine::{mana_lots::Quality, *};

fn unavailable(game: &mut Game, action: Action) {
    assert!(!game.legal_actions().contains(&action));
    reject(game, action);
}

fn automatic(game: &mut Game) -> AutoTapResult {
    let actor = game.actor().unwrap();
    let id = game.observe(actor).attempt.unwrap().attempt_id;
    game.auto_pay_mana(actor, game.revision(), id, &Default::default())
        .unwrap()
}

fn complete(game: &mut Game, payment: Mana) {
    let report = automatic(game);
    assert_eq!(report.status, AutoTapStatus::Completed, "{report:?}");
    assert_eq!(report.payment, Some(payment));
}

#[test]
fn affordable_proposals_match_normal_play_from_either_seat() {
    let lions = Card::from_name("Savannah Lions").unwrap();
    let deck = [vec![Card::Plains; 4], vec![lions; 4]].concat();
    for player in [Player::P0, Player::P1] {
        let config = Config {
            decks: [deck.clone(), deck.clone()],
            seed: 37,
            starting_player: player,
            deck_rules: DeckRules::Freeform,
        };
        let mut game = Game::new_with_proposal_affordability(config.clone()).unwrap();
        let mut manual = Game::new(config).unwrap();
        for g in [&mut game, &mut manual] {
            for step in [
                Action::Keep,
                Action::Keep,
                Action::FinishOpeningHand,
                Action::FinishOpeningHand,
                Action::Pass,
                Action::Pass,
            ] {
                act(g, step);
            }
            let spell = g
                .observe(player)
                .objects
                .into_iter()
                .find(|o| o.zone == Zone::Hand && o.card == lions)
                .unwrap();
            let cast = Action::AnnounceCast { card: spell.id };
            unavailable(g, cast.clone());
            choose(g, |a| matches!(a, Action::PlayLand { .. }));
            assert!(g.legal_actions().contains(&cast));
            act(g, cast);
        }
        assert_eq!(game.legal_actions(), manual.legal_actions());
        complete(&mut game, [1, 0, 0, 0, 0, 0]);
        choose(&mut manual, |a| matches!(a, Action::TapMana { .. }));
        pay(&mut manual);
        assert_eq!(game.snapshot(), manual.snapshot());
        assert_eq!(game.revision(), manual.revision());
    }
}

#[test]
fn floating_mana_respects_the_cast_origin_and_leaves_activation_mana_unspent() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[0].mana = [0, 0, 0, 1, 0, 2];
    for restriction in [
        ManaRestrictionView::CastFromExile,
        ManaRestrictionView::AbilityActivation,
    ] {
        game.add_quality_mana(
            player,
            [0, 0, 0, 0, 0, 1],
            Some(Quality {
                restriction,
                ..Quality::ORDINARY
            }),
        );
    }
    let hand = put(&mut game, player, "Hill Giant", Zone::Hand);
    unavailable(&mut game, Action::AnnounceCast { card: hand });
    let card = put(&mut game, player, "Hill Giant", Zone::Exile);
    game.grant_exile_play_permission(player, game.object_ref(card), false);
    act(&mut game, Action::AnnounceExile { card });
    complete(&mut game, [0, 0, 0, 1, 0, 3]);
    assert_eq!(game.mana_lots(player).len(), 1);
    assert_eq!(
        game.mana_lots(player)[0].quality.restriction,
        ManaRestrictionView::AbilityActivation
    );
}

#[test]
fn a_single_dual_land_cannot_pay_both_colored_symbols() {
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    put(&mut game, p, "Concealed Courtyard", Zone::Battlefield);
    let card = put(&mut game, p, "Amalia Benavides Aguirre", Zone::Hand);
    let cast = Action::AnnounceCast { card };
    unavailable(&mut game, cast.clone());
    put(&mut game, p, "Plains", Zone::Battlefield);
    act(&mut game, cast);
    complete(&mut game, [1, 0, 1, 0, 0, 0]);
    assert_eq!(game.state.players[0].mana, [0, 0, 0, 0, 0, 1]);
}

#[test]
fn fomori_vault_needs_another_source_for_its_own_tap_and_discard_activation() {
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[0].mana = [0; 6];
    let card = put(&mut game, p, "Fomori Vault", Zone::Battlefield);
    let discard = put(&mut game, p, "Hill Giant", Zone::Hand);
    let object = game.object_ref(discard);
    let activate = Action::AnnounceActivate {
        card,
        ability: 1,
        counter_payment: Default::default(),
    };
    for _ in 0..2 {
        put(&mut game, p, "Mountain", Zone::Battlefield);
    }
    unavailable(&mut game, activate.clone());
    put(&mut game, p, "Mountain", Zone::Battlefield);
    act(&mut game, activate);
    act(&mut game, Action::ChooseAdditionalCost { object });
    complete(&mut game, [0, 0, 0, 3, 0, 0]);
    assert!(game.object_view(card).tapped);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn a_conditional_land_can_manually_fund_an_admitted_spell() {
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[0].mana = [0; 6];
    let verge = put(&mut game, p, "Riverpyre Verge", Zone::Battlefield);
    let card = put(&mut game, p, "Opt", Zone::Hand);
    let cast = Action::AnnounceCast { card };
    unavailable(&mut game, cast.clone());
    let mountain = put(&mut game, p, "Mountain", Zone::Battlefield);
    game.state.objects[mountain as usize].tapped = true;
    act(&mut game, cast);
    // The tapped Mountain enables the Verge's conditional blue mode. The
    // helper only prices unconditional modes, leaving the manual one intact.
    let before = game.snapshot();
    let revision = game.revision();
    let report = automatic(&mut game);
    assert_eq!(report.status, AutoTapStatus::InsufficientSupportedMana);
    assert!(report.actions.is_empty());
    assert_eq!(game.snapshot(), before);
    assert_eq!(game.revision(), revision);
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana { card, production, .. }
            if *card == verge && *production == [0, 1, 0, 0, 0, 0])
    });
    complete(&mut game, [0, 1, 0, 0, 0, 0]);
}

#[test]
fn graveyard_discount_is_locked_before_tapping() {
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[0].mana = [0; 6];
    for _ in 0..2 {
        put(&mut game, p, "Island", Zone::Battlefield);
    }
    let card = put(&mut game, p, "Eddymurk Crab", Zone::Hand);
    for _ in 0..4 {
        put(&mut game, p, "Opt", Zone::Graveyard);
    }
    unavailable(&mut game, Action::AnnounceCast { card });
    put(&mut game, p, "Opt", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card });
    complete(&mut game, [0, 2, 0, 0, 0, 0]);
}

#[test]
fn kicker_and_offspring_require_the_entire_chosen_price() {
    let p = Player::P0;
    for (name, decline, accept, base, full) in [
        (
            "Consult the Star Charts",
            Action::ChooseKicker { pay: false },
            Action::ChooseKicker { pay: true },
            [0, 1, 0, 0, 0, 1],
            [0, 2, 0, 0, 0, 2],
        ),
        (
            "Starscape Cleric",
            Action::ChooseOffspring { pay: false },
            Action::ChooseOffspring { pay: true },
            [0, 0, 1, 0, 0, 1],
            [0, 0, 2, 0, 0, 3],
        ),
    ] {
        let mut game = scenario(p);
        let card = put(&mut game, p, name, Zone::Hand);
        for (choice, price) in [(decline, base), (accept.clone(), full)] {
            let mut branch = game.clone();
            branch.state.players[0].mana = price;
            act(&mut branch, Action::AnnounceCast { card });
            assert_eq!(automatic(&mut branch).status, AutoTapStatus::NeedsDecision);
            if price == base {
                unavailable(&mut branch, accept.clone());
            }
            act(&mut branch, choice);
            complete(&mut branch, price);
        }
    }
}
