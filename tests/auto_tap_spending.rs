//! Opportunity costs and actual lot debits are observable through the ordinary payment actions.

use crate::support::*;
use rustmage::{AutoTapOptions, AutoTapStatus};
use rustmage_core::cards::ManaRetention;
use rustmage_core::engine::{mana_lots::Quality, *};

const BLUE: [u32; 6] = [0, 1, 0, 0, 0, 0];

#[test]
fn reserving_a_declared_harmonizer_leaves_the_later_tap_payable() {
    let payer = Player::P0;
    let mut game = scenario(payer);
    game.state.players[0].mana = [0, 0, 0, 2, 0, 3];
    let elves = put(&mut game, payer, "Llanowar Elves", Zone::Battlefield);
    let forest = put(&mut game, payer, "Forest", Zone::Battlefield);
    let spell = put(&mut game, payer, "Channeled Dragonfire", Zone::Graveyard);
    act(&mut game, Action::AnnounceHarmonize { card: spell });
    let harmonizer = game.object_ref(elves);
    act(
        &mut game,
        Action::ChooseHarmonizer {
            object: Some(harmonizer),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(payer.other()),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let root = game.snapshot();
    let options = AutoTapOptions {
        protected_sources: vec![game.object_ref(forest)],
        ..Default::default()
    };
    let declined = pay_selected(&mut game, &options);
    assert_eq!(declined.status, AutoTapStatus::InsufficientSupportedMana);
    assert_eq!(game.snapshot(), root);

    let plan = pay_selected(&mut game, &Default::default());
    assert!(game.object_view(forest).tapped);
    assert_eq!(plan.status, AutoTapStatus::Paid);
    assert!(!game.state.objects[elves as usize].tapped);
    let costs = game
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap();
    let clause = costs
        .clauses
        .iter()
        .position(|row| row.clause == CastCostClause::Harmonize(harmonizer))
        .unwrap() as u16;
    act(&mut game, Action::ChooseCastCost { clause });
    settle(&mut game);
    assert!(game.state.objects[elves as usize].tapped);
    assert_eq!(game.state.players[1].life, 18);
}

fn pay_selected(game: &mut Game, options: &AutoTapOptions) -> AutoTapResult {
    let actor = game.actor().unwrap();
    let id = game.observe(actor).attempt.unwrap().attempt_id;
    let revision = game.revision();
    let before = game.snapshot();
    let plan = game
        .plan_mana_payment(actor, revision, id, options)
        .unwrap();
    assert_eq!(game.snapshot(), before);
    assert_eq!(
        game.auto_pay_mana(actor, revision, id, options).unwrap(),
        plan
    );
    plan
}

#[test]
fn an_external_ability_layer_hands_off_before_permanent_pricing() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[0].mana = [0; 6];
    put(&mut game, player, "Food Fight", Zone::Battlefield);
    for _ in 0..12 {
        let creature = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
        game.state.objects[creature as usize].summoning_sick = true;
    }
    let island = put(&mut game, player, "Island", Zone::Battlefield);
    let spell = put(&mut game, player, "Spectral Sailor", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    Game::take_auto_tap_inventory_counts();
    let before = game.snapshot();
    let result = pay_selected(&mut game, &Default::default());
    assert_eq!(result.status, AutoTapStatus::NeedsDecision);
    assert_eq!(game.snapshot(), before);
    assert_eq!(Game::take_auto_tap_inventory_counts(), (0, 0));
    act(&mut game, Action::TapMana { card: island });
    assert_eq!(
        pay_selected(&mut game, &Default::default()).status,
        AutoTapStatus::Completed
    );
}

#[test]
fn lethal_treasure_trigger_is_avoided_with_floating_or_untapped_treasure() {
    for empty_library in [false, true] {
        for floating in [true, false] {
            let player = Player::P0;
            let mut game = scenario(player);
            game.state.players[0].mana = [0; 6];
            if empty_library {
                game.state.players[0].library.clear();
            } else {
                game.state.players[0].life = 1;
            }
            put(&mut game, player, "Smaug, Wicked Worm", Zone::Battlefield);
            let island = put(&mut game, player, "Island", Zone::Battlefield);
            let treasure = game.state.objects.len() as CardId;
            game.create_tokens(player, super::treasure(), 1, false);
            if floating {
                choose(
                    &mut game,
                    |a| matches!(a, Action::ActivateMana { card, production, .. } if *card == treasure && *production == BLUE),
                );
                act(&mut game, Action::TapMana { card: island });
            }
            let spell = put(&mut game, player, "Spectral Sailor", Zone::Hand);
            act(&mut game, Action::AnnounceCast { card: spell });
            let plan = pay_selected(&mut game, &Default::default());
            assert_eq!(plan.status, AutoTapStatus::Completed);
            let cast = game
                .state
                .stack
                .iter()
                .find(|item| item.source.is_some_and(|s| s.id == spell))
                .unwrap();
            assert!(!cast.cast.unwrap().treasure_mana_spent);
            assert!(game.state.objects[island as usize].tapped);
            assert_eq!(game.on_battlefield(treasure), !floating);
        }
    }
}

#[test]
fn expiring_spend_preserves_a_turn_retained_unit_of_the_same_color() {
    let player = Player::P1;
    for retained_first in [false, true] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        for retained in [retained_first, !retained_first] {
            let quality = Quality {
                retention: if retained {
                    ManaRetention::Turn
                } else {
                    ManaRetention::Step
                },
                restriction: ManaRestrictionView::CreatureSpells,
                ..Quality::ORDINARY
            };
            game.add_quality_mana(player, BLUE, Some(quality));
        }
        let spell = put(&mut game, player, "Spectral Sailor", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        let plan = pay_selected(&mut game, &Default::default());
        assert_eq!(plan.status, AutoTapStatus::Completed);
        assert!(
            plan.actions
                .iter()
                .any(|a| matches!(a, Action::ChooseManaLotSpend { .. }))
        );
        assert_eq!(game.mana_lots(player).len(), 1);
        assert_eq!(
            game.mana_lots(player)[0].quality.retention,
            ManaRetention::Turn
        );
    }
}

#[test]
fn two_painful_sources_do_not_spend_the_last_life() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    game.state.players[0].life = 2;
    for _ in 0..2 {
        put(&mut game, player, "Starting Town", Zone::Battlefield);
    }
    let spell = put(&mut game, player, "Day of Judgment", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let before = game.snapshot();
    let revision = game.revision();
    let response = pay_selected(
        &mut game,
        &AutoTapOptions {
            allow_life_payment: true,
            ..Default::default()
        },
    );
    assert_eq!(response.status, AutoTapStatus::NeedsDecision);
    assert!(response.actions.is_empty());
    assert_eq!(game.snapshot(), before);
    assert_eq!(game.revision(), revision);
}

#[test]
fn a_painful_source_preserves_life_committed_to_the_enclosing_activation() {
    let player = Player::P0;
    for available_life in [3, 4] {
        let mut game = scenario(player);
        game.state.players[0].life = available_life;
        game.state.players[0].mana = [0, 0, 0, 0, 0, 1];
        put(&mut game, player, "Starting Town", Zone::Battlefield);
        let draw = put(&mut game, player, "Lunar Convocation", Zone::Battlefield);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: draw,
                ability: 0,
                counter_payment: Default::default(),
            },
        );
        let before = game.snapshot();
        let response = pay_selected(
            &mut game,
            &AutoTapOptions {
                allow_life_payment: true,
                ..Default::default()
            },
        );
        if available_life == 3 {
            assert_eq!(response.status, AutoTapStatus::InsufficientSupportedMana);
            assert_eq!(game.snapshot(), before);
        } else {
            assert_eq!(response.status, AutoTapStatus::Completed);
            assert_eq!(game.state.players[0].life, 1);
        }
    }
}

#[test]
fn snow_cost_returns_control_with_the_exact_manual_payment_intact() {
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let haven = put(&mut game, p, "Faceless Haven", Zone::Battlefield);
    for name in [
        "Snow-Covered Island",
        "Snow-Covered Plains",
        "Snow-Covered Forest",
    ] {
        let card = put(&mut game, p, name, Zone::Battlefield);
        act(&mut game, Action::TapMana { card });
    }
    act(
        &mut game,
        Action::AnnounceActivate {
            card: haven,
            ability: 1,
            counter_payment: Default::default(),
        },
    );
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.snow.unwrap().required, 3);
    let before = game.snapshot();
    let revision = game.revision();
    let plan = pay_selected(&mut game, &Default::default());
    assert_eq!(plan.status, AutoTapStatus::NeedsDecision);
    assert!(plan.actions.is_empty() && plan.payment.is_none());
    assert_eq!(game.snapshot(), before);
    assert_eq!(game.revision(), revision);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&game, haven), (4, 3));
}

#[test]
fn a_filter_with_alternative_lot_allocations_is_left_to_the_payer() {
    let p = Player::P0;
    let mut game = scenario(p);
    let shores = put(&mut game, p, "Unknown Shores", Zone::Battlefield);
    let spell = put(&mut game, p, "Nyxborn Courser", Zone::Hand);
    let white = [1, 0, 0, 0, 0, 0];
    let green = [0, 0, 0, 0, 1, 0];
    game.state.players[0].mana = [1, 0, 0, 0, 1, 0];
    game.add_quality_mana(
        p,
        green,
        Some(Quality {
            retention: ManaRetention::Turn,
            ..Quality::ORDINARY
        }),
    );
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::AnnounceMana {
            card: shores,
            ability: 1,
            counter_payment: Default::default(),
            production: white,
        },
    );
    // Either green can pay the filter. Trying all splits and checking
    // the parent once per split does not belong in an automatic request.
    let id = game.attempt_view(p).unwrap().attempt_id;
    let revision = game.revision();
    let root = game.snapshot();
    let options = AutoTapOptions::default();
    let plan = game.plan_mana_payment(p, revision, id, &options).unwrap();
    assert_eq!(plan.status, AutoTapStatus::NeedsDecision);
    assert!(plan.actions.is_empty() && plan.payment.is_none());
    assert_eq!(game.auto_pay_mana(p, revision, id, &options).unwrap(), plan);
    assert_eq!(game.snapshot(), root);
    assert_eq!(game.revision(), revision);

    act(&mut game, Action::PayCosts { payment: green });
    for amount in [0, 1] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseManaLotSpend { amount });
        assert_eq!(branch.attempt_view(p).unwrap().parent_attempt_id, None);
        act(
            &mut branch,
            Action::PayCosts {
                payment: [2, 0, 0, 0, 1, 0],
            },
        );
        assert!(branch.attempt_view(p).is_none());
    }
}

#[test]
fn nested_mana_does_not_spend_life_reserved_for_the_parent() {
    let p = Player::P0;
    for life in [3, 4] {
        let mut game = scenario(p);
        game.state.players[0].life = life;
        game.state.players[0].mana = [0; 6];
        let dredger = put(&mut game, p, "Treasure Dredger", Zone::Battlefield);
        let shores = put(&mut game, p, "Unknown Shores", Zone::Battlefield);
        put(&mut game, p, "Myr Convert", Zone::Battlefield);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: dredger,
                ability: 0,
                counter_payment: Default::default(),
            },
        );
        act(
            &mut game,
            Action::AnnounceMana {
                card: shores,
                ability: 1,
                counter_payment: Default::default(),
                production: BLUE,
            },
        );
        let before = game.snapshot();
        let options = AutoTapOptions {
            allow_life_payment: true,
            ..Default::default()
        };
        let child = pay_selected(&mut game, &options);
        if life == 3 {
            assert_eq!(child.status, AutoTapStatus::InsufficientSupportedMana);
            assert_eq!(game.snapshot(), before);
        } else {
            assert_eq!(child.status, AutoTapStatus::Completed);
            assert_eq!(
                pay_selected(&mut game, &options).status,
                AutoTapStatus::Completed
            );
            assert_eq!(game.state.players[0].life, 1);
        }
    }
}

#[test]
fn untap_choice_returns_to_the_player_with_the_mana_window_closed() {
    let payer = Player::P0;
    let mut game = scenario(payer);
    game.state.players[0].mana = [0; 6];
    let fountain = put(&mut game, payer, "Halo Fountain", Zone::Battlefield);
    let plains = put(&mut game, payer, "Plains", Zone::Battlefield);
    let bears = put(&mut game, payer, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[bears as usize].tapped = true;
    act(
        &mut game,
        Action::AnnounceActivate {
            card: fountain,
            ability: 0,
            counter_payment: Default::default(),
        },
    );
    let id = game.attempt_view(payer).unwrap().attempt_id;
    assert!(game.observe(payer).payment_request.is_some());
    let plan = pay_selected(&mut game, &Default::default());
    assert_eq!(plan.status, AutoTapStatus::Paid);
    assert!(game.object_view(plains).tapped);
    let attempt = game.attempt_view(payer).unwrap();
    assert_eq!(attempt.attempt_id, id);
    assert!(attempt.mana_window_closed);
    assert!(game.observe(payer).payment_request.is_none());
    assert_eq!(attempt.stage, AttemptStage::PayCosts);
    assert!(game.object_view(bears).tapped);
    let before = game.snapshot();
    assert_eq!(
        pay_selected(&mut game, &Default::default()).status,
        AutoTapStatus::NeedsDecision
    );
    assert_eq!(game.snapshot(), before);
    let object = game.object_ref(bears);
    act(&mut game, Action::ChooseAdditionalCost { object });
    assert!(!game.object_view(bears).tapped);
    let receipt = game.last_attempt_outcome_view(payer).unwrap();
    assert_eq!(receipt.attempt_id, id);
    assert_eq!(receipt.outcome, AttemptOutcome::Completed);
}

#[test]
fn replacement_during_payment_preserves_the_attempt_and_its_receipt() {
    let payer = Player::P0;
    let mut game = scenario(payer);
    let mana = [0, 0, 0, 3, 0, 0];
    game.state.players[0].mana = mana;
    let vault = put(&mut game, payer, "Fomori Vault", Zone::Battlefield);
    let discard = put(&mut game, payer, "Progenitus", Zone::Hand);
    put(&mut game, payer.other(), "Rest in Peace", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: vault,
            ability: 1,
            counter_payment: Default::default(),
        },
    );
    let object = game.object_ref(discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    let attempt = game.attempt_view(payer).unwrap();
    let before = game.snapshot();
    assert_eq!(
        pay_selected(&mut game, &Default::default()).status,
        AutoTapStatus::NeedsDecision
    );
    assert_eq!(game.snapshot(), before);

    // Paying by hand reaches a strategic replacement choice. The suspended
    // action still belongs to this payer until the replacement has settled.
    act(&mut game, Action::PayCosts { payment: mana });
    assert!(game.observe(payer).zone_replacement_choice.is_some());
    assert!(game.last_attempt_outcome_view(payer).is_none());
    assert!(game.attempt_view(payer.other()).is_none());
    for (effect, destination) in [
        (ZoneReplacementKind::Exile, Zone::Exile),
        (ZoneReplacementKind::RevealShuffle, Zone::Library),
    ] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseZoneReplacement { effect });
        assert_eq!(branch.object_view(discard).zone, destination);
        assert_eq!(
            branch.state.stack.last().unwrap().id,
            attempt.context.unwrap()
        );
        assert!(branch.attempt_view(payer).is_none());
        let receipt = branch
            .last_attempt_outcome_view(payer)
            .expect("completed activation");
        assert_eq!(receipt.attempt_id, attempt.attempt_id);
        assert_eq!(receipt.outcome, AttemptOutcome::Completed);
        assert!(branch.last_attempt_outcome_view(payer.other()).is_none());
    }
    let pending = game.attempt_view(payer).unwrap();
    assert_eq!(pending.attempt_id, attempt.attempt_id);
    assert!(pending.mana_window_closed);
    let before = game.snapshot();
    assert_eq!(
        pay_selected(&mut game, &Default::default()).status,
        AutoTapStatus::NeedsDecision
    );
    assert_eq!(game.snapshot(), before);
}
