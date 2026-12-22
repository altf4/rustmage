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
fn linear_lookup_for_repeated_play_permissions_with_no_graveyard_cards() {
    let mut game = scenario(Player::P0);
    let card = put(&mut game, Player::P0, "Forest", Zone::Hand);
    for _ in 0..96 {
        put(
            &mut game,
            Player::P0,
            "Overflow Submatrix",
            Zone::Battlefield,
        );
    }
    Game::take_relation_reads();
    let action = Action::PlayLand { card };
    assert!(game.legal_actions().contains(&action));
    let reads = Game::take_relation_reads();
    assert!(
        reads <= 16 * game.state.objects.len(),
        "{reads} source reads for an empty graveyard"
    );
    act(&mut game, action);
}

#[test]
fn linear_lookup_merges_distinct_tap_bonuses_with_existing_lots_once() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let elf = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let spell = put(&mut game, player, "Llanowar Elves", Zone::Hand);
    let n = 20;
    for _ in 0..n {
        let cub = put(&mut game, player, "Badgermole Cub", Zone::Battlefield);
        game.state.objects[cub as usize].tapped = true;
    }
    for _ in 0..n * n {
        let mountain = put(&mut game, player, "Mountain", Zone::Battlefield);
        game.state.objects[mountain as usize].tapped = true;
        game.add_quality_mana(
            player,
            [0, 0, 0, 1, 0, 0],
            Some(Quality {
                producer: Some(game.object_ref(mountain)),
                ..Quality::ORDINARY
            }),
        );
    }
    assert_eq!(game.mana_lots(player).len(), n * n);
    act(&mut game, Action::AnnounceCast { card: spell });
    let tap = Action::TapMana { card: elf };
    Game::take_relation_reads();
    assert_eq!(
        game.check_work(|| game.visit_requested_actions(Some(&tap), |a| a == tap)),
        Some(true)
    );
    let reads = Game::take_relation_reads();
    assert!(
        reads <= 10 * (n * n + n + 1),
        "{reads} lot reads for one proposed tap"
    );
    act(&mut game, tap);
    assert_eq!(game.mana_lots(player).len(), n * n + n + 1);
    assert_eq!(game.state.players[player.index()].mana[4], (n + 1) as u32);
    pay(&mut game);
}

#[test]
fn batched_tap_bonuses_match_sequential_receipts_in_producer_order() {
    let player = Player::P0;
    let mut game = scenario(player);
    let card = put(&mut game, player, "Badgermole Cub", Zone::Battlefield);
    let before = game.object_ref(card);
    game.move_object(card, Zone::Exile);
    game.move_object(card, Zone::Battlefield);
    let after = game.object_ref(card);
    assert_ne!(before, after);
    let mut producers = Vec::new();
    for producer in [before, after] {
        for flags in 0..16 {
            producers.push(Quality {
                producer: Some(producer),
                creature_source: flags & 1 != 0,
                snow_source: flags & 2 != 0,
                treasure_source: flags & 4 != 0,
                cave_source: flags & 8 != 0,
                ..Quality::ORDINARY
            });
        }
    }
    let green = [0, 0, 0, 0, 1, 0];
    let blue = [0, 1, 0, 0, 0, 0];
    game.add_quality_mana(
        player,
        green,
        Some(Quality {
            restriction: ManaRestrictionView::AbilityActivation,
            ..producers[0]
        }),
    );
    game.add_quality_mana(player, blue, Some(producers[27]));
    let mut serial = game.clone();
    let batch = producers
        .iter()
        .rev()
        .map(|&q| (q, green))
        .chain(producers.iter().map(|&q| (q, blue)))
        .collect::<Vec<_>>();
    for &(quality, mana) in &batch {
        serial.add_quality_mana(player, mana, Some(quality));
        game.add_mana(player, mana);
    }
    game.add_tap_bonus_lots(player, &batch);
    assert_eq!(game.mana_lots(player).len(), 33);
    assert_eq!(game.mana_lots(player), serial.mana_lots(player));
    assert_eq!(game.snapshot(), serial.snapshot());
}

#[test]
fn spending_indexes_each_floating_producer_once_after_manual_handoff() {
    let player = Player::P0;
    for n in [12, 32, 256] {
        let mut game = scenario(player);
        game.state.players[0].mana = [0; 6];
        let mut expected = Vec::new();
        for _ in 0..n {
            let id = put(&mut game, player, "Forest", Zone::Battlefield);
            game.state.objects[id as usize].tapped = true;
            let source = game.object_ref(id);
            game.add_quality_mana(
                player,
                [0, 0, 0, 0, 1, 0],
                Some(Quality {
                    producer: Some(source),
                    ..Quality::ORDINARY
                }),
            );
            expected.push(ManaSourcePayment {
                source,
                amount: 1,
                cave: false,
            });
        }
        let card = put(&mut game, player, "Nature's Rhythm", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card });
        act(&mut game, Action::ChooseX { value: n - 2 });
        let id = game.observe(player).attempt.unwrap().attempt_id;
        Game::take_relation_reads();
        let outcome = game
            .auto_pay_mana(player, game.revision(), id, &Default::default())
            .unwrap();
        if n <= 12 {
            assert_eq!(outcome.status, AutoTapStatus::Completed, "{outcome:?}");
            assert_eq!(outcome.actions.len(), 1);
            assert_eq!(outcome.payment, Some([0, 0, 0, 0, n, 0]));
        } else {
            assert_eq!(outcome.status, AutoTapStatus::NeedsDecision);
            assert!(outcome.actions.is_empty());
            // Large pools require the explicit payment. Its receipts use
            // the same accounting as the automatic payment above.
            pay(&mut game);
        }
        let reads = Game::take_relation_reads();
        let spell = game
            .state
            .stack
            .iter()
            .find(|item| item.kind == StackKind::Spell)
            .unwrap();
        assert_eq!(spell.mana_provenance.as_ref().unwrap().sources, expected);
        assert!(
            reads <= 12 * n as usize,
            "{reads} lot and receipt reads for {n} floating sources"
        );
    }
}

#[test]
fn spending_separates_cave_status_and_exact_generations_of_one_producer() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[0].mana = [0; 6];
    let spell = put(&mut game, player, "Nature's Rhythm", Zone::Hand);
    let id = put(&mut game, player, "Forest", Zone::Battlefield);
    let old = game.object_ref(id);
    game.move_object(id, Zone::Exile);
    game.move_object(id, Zone::Battlefield);
    let new = game.object_ref(id);
    assert_ne!(old, new);
    for (source, cave_source, snow_source, units) in [
        (new, false, false, 5),
        (old, false, false, 2),
        (new, true, false, 3),
        (new, false, true, 4),
    ] {
        game.add_quality_mana(
            player,
            [0, 0, 0, 0, units, 0],
            Some(Quality {
                producer: Some(source),
                cave_source,
                snow_source,
                ..Quality::ORDINARY
            }),
        );
    }
    let purpose =
        game.spell_mana_purpose_for_card(player, spell, game.state.objects[spell as usize].card);
    let spent = game
        .spend_mana_for(player, [0, 0, 0, 0, 14, 0], purpose)
        .provenance
        .unwrap();
    assert_eq!(spent.snow_mana_spent, 4);
    assert_eq!(
        spent.sources,
        [
            ManaSourcePayment {
                source: new,
                amount: 9,
                cave: false
            },
            ManaSourcePayment {
                source: old,
                amount: 2,
                cave: false
            },
            ManaSourcePayment {
                source: new,
                amount: 3,
                cave: true
            },
        ]
    );
}

#[test]
fn floating_copy_mana_remembers_inert_sources_once_in_exact_order() {
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[0].mana = [0; 6];
    let spell = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    let mut sources = Vec::new();
    for _ in 0..192 {
        let id = put(&mut game, p, "Mountain", Zone::Battlefield);
        sources.push(ManaCopySource::capture(&game, id));
    }
    for &copy in sources.iter().rev() {
        for cave_source in [false, true] {
            game.add_quality_mana(
                p,
                [0, 0, 0, 1, 0, 0],
                Some(Quality {
                    producer: Some(copy.object),
                    copy_source: Some(copy),
                    cave_source,
                    spell_bonus: ManaSpellBonusView::CopyRedInstantSorcery,
                    ..Quality::ORDINARY
                }),
            );
        }
    }
    let purpose =
        game.spell_mana_purpose_for_card(p, spell, game.state.objects[spell as usize].card);
    let mut branch = game.clone();
    let n = sources.len() * 2;
    Game::limit_next_legality_check(64 * n);
    let spent = game
        .check_work(|| branch.spend_mana_for(p, [0, 0, 0, n as u32, 0, 0], purpose))
        .expect("one payment must not insert into sorted history per lot");
    assert!(spent.copies.is_none());
    assert_eq!(
        branch.inert_mana_copy_source_views(),
        sources.into_iter().map(|s| s.object).collect::<Vec<_>>()
    );
    assert!(game.inert_mana_copy_source_views().is_empty());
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
