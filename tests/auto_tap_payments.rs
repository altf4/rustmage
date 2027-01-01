//! Agent-assisted payments use the same primitive actions and rules as manual play.
use crate::support::*;
use rustmage::{AutoTapOptions, AutoTapResult, AutoTapStatus, ManaCost};
use rustmage_core::cards::{BasicLandType, EntryChoiceValue};
use rustmage_core::engine::*;

fn window(player: Player) -> Game {
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    game
}

fn announce_spell(game: &mut Game, player: Player, name: &str) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    act(game, Action::AnnounceCast { card });
    card
}

fn request(game: &Game) -> (Player, u64, u64) {
    let actor = game.actor().unwrap();
    (
        actor,
        game.revision(),
        game.observe(actor).attempt.unwrap().attempt_id,
    )
}

/// A preview is read-only. Its actions can be applied on an independently
/// owned clone even after the parent has gone away or its caller has restored.
fn verified_payment(game: &mut Game, options: &AutoTapOptions) -> AutoTapResult {
    let (actor, revision, announcement) = request(game);
    let root = game.snapshot();
    let plan = game
        .plan_mana_payment(actor, revision, announcement, options)
        .unwrap();
    assert_eq!(plan.status, AutoTapStatus::Completed, "{plan:?}");
    assert_eq!(plan.attempt_id, announcement);
    assert_eq!(plan.revision, revision);
    assert_eq!((game.snapshot(), game.revision()), (root.clone(), revision));
    assert!(!plan.actions.is_empty());
    let mut indexed = game.clone();
    let mut raw = {
        let parent = game.clone();
        parent.clone()
    };
    for action in &plan.actions {
        let next = raw.actor().unwrap();
        raw.apply(next, action.clone()).unwrap();
        let menu = indexed.legal_action_space();
        if let Some(index) = menu.choices.iter().position(|a| a == action) {
            indexed
                .apply_index(next, indexed.revision(), index)
                .unwrap();
        } else {
            // Numeric domains accept raw values beyond the indexed representatives.
            indexed.apply(next, action.clone()).unwrap();
        }
        assert_eq!(raw.snapshot(), indexed.snapshot());
    }
    let committed = game
        .auto_pay_mana(actor, revision, announcement, options)
        .unwrap();
    assert_eq!(committed, plan);
    assert_eq!(game.snapshot(), raw.snapshot());
    assert_eq!(game.revision(), raw.revision());
    assert_eq!(game.revision() - revision, plan.actions.len() as u64);
    indexed.restore(&root).unwrap();
    let restored_revision = indexed.revision();
    assert!(matches!(
        indexed.auto_pay_mana(actor, revision, announcement, options),
        Err(Error::StaleRevision)
    ));
    assert_eq!(indexed.revision(), restored_revision);
    assert_eq!(indexed.snapshot(), root);
    let replay = indexed
        .auto_pay_mana(actor, restored_revision, announcement, options)
        .unwrap();
    assert_eq!(replay.actions, plan.actions);
    assert_eq!(indexed.snapshot(), raw.snapshot());
    plan
}

#[test]
fn gilded_lotus_uses_the_remaining_color_after_two_white_taps() {
    for player in [Player::P0, Player::P1] {
        let mut game = window(player);
        let plains = put(&mut game, player, "Plains", Zone::Battlefield);
        let gate = put(&mut game, player, "Orzhov Guildgate", Zone::Battlefield);
        let lotus = put(&mut game, player, "Gilded Lotus", Zone::Battlefield);
        announce_spell(&mut game, player, "Aron, Benalia's Ruin");
        let mut automatic = game.clone();
        let result = verified_payment(&mut automatic, &AutoTapOptions::default());
        assert_eq!(result.payment, Some([2, 0, 1, 0, 0, 0]));
        act(&mut game, Action::TapMana { card: plains });
        let white=game.legal_actions().into_iter().find(|a| matches!(a,Action::ActivateMana{card,production:[1,0,0,0,0,0],..} if *card==gate)).expect("the Lotus can supply black");
        act(&mut game, white);
        choose(
            &mut game,
            |a| matches!(a,Action::ActivateMana{card,production:[0,0,3,0,0,0],..} if *card==lotus),
        );
        pay(&mut game);
        assert_eq!(game.state.players[player.index()].mana, [0, 0, 2, 0, 0, 0]);
    }
}

#[test]
fn gilded_lotus_leaves_fixed_colors_to_their_only_producers() {
    for battlefield in [
        ["Gilded Lotus", "Plains", "Plains"],
        ["Plains", "Plains", "Gilded Lotus"],
    ] {
        let p = Player::P0;
        let mut game = window(p);
        for name in battlefield {
            put(&mut game, p, name, Zone::Battlefield);
        }
        announce_spell(&mut game, p, "Aron, Benalia's Ruin");
        let paid = verified_payment(&mut game, &AutoTapOptions::default());
        assert_eq!(paid.payment, Some([2, 0, 1, 0, 0, 0]));
        assert_eq!(game.state.players[p.index()].mana, [0, 0, 2, 0, 0, 0]);
    }
}

#[test]
fn jeskai_three_duals_and_overlap_pay_the_actual_cast_in_both_seats() {
    for player in [Player::P0, Player::P1] {
        for lands in [
            ["Stomping Ground", "Steam Vents", "Azorius Guildgate"],
            ["Commercial District", "Steam Vents", "Meticulous Archive"],
            ["Mystic Monastery", "Steam Vents", "Plains"],
        ] {
            let mut game = window(player);
            let ids = lands.map(|name| put(&mut game, player, name, Zone::Battlefield));
            let spell = announce_spell(&mut game, player, "Narset, Jeskai Waymaster");
            let paid = verified_payment(&mut game, &AutoTapOptions::default());
            assert_eq!(paid.payment, Some([1, 1, 0, 1, 0, 0]));
            assert!(ids.iter().all(|&id| game.object_view(id).tapped));
            assert_eq!(game.object_view(spell).zone, Zone::Stack);
            assert_eq!(
                game.state.stack.last().unwrap().cast.unwrap().payment,
                paid.payment.unwrap()
            );
        }
    }
}

#[test]
fn opposing_passage_leaves_the_payers_island_available_for_opt() {
    for payer in [Player::P0, Player::P1] {
        let opponent = payer.other();
        let mut game = window(opponent);
        game.state.players[payer.index()].mana = [0; 6];
        let passage = put(&mut game, opponent, "Multiversal Passage", Zone::Hand);
        act(&mut game, Action::PlayLand { card: passage });
        act(
            &mut game,
            Action::ChooseEntryValue {
                value: EntryChoiceValue::BasicLandType(BasicLandType::Island),
            },
        );
        act(&mut game, Action::ChooseEntryLife { pay: true });
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(payer));

        // The opponent's land alone cannot fund the announcement.
        let mut only_passage = game.clone();
        let card = put(&mut only_passage, payer, "Opt", Zone::Hand);
        reject(&mut only_passage, Action::AnnounceCast { card });

        let island = put(&mut game, payer, "Island", Zone::Battlefield);
        let mut granted = game.clone();
        put(&mut granted, opponent, "Food Fight", Zone::Battlefield);
        announce_spell(&mut granted, payer, "Opt");
        let (_, revision, announcement) = request(&granted);
        assert_eq!(
            granted
                .plan_mana_payment(payer, revision, announcement, &Default::default())
                .unwrap()
                .status,
            AutoTapStatus::NeedsDecision
        );

        let opt = put(&mut game, payer, "Opt", Zone::Hand);
        let announce = Action::AnnounceCast { card: opt };
        assert!(game.observe(payer).actions.contains(&announce));
        act(&mut game, announce);
        let result = verified_payment(&mut game, &Default::default());
        assert!(result.actions.contains(&Action::TapMana { card: island }));
        assert_eq!(result.payment, Some([0, 1, 0, 0, 0, 0]));
        assert_eq!(game.object_view(opt).zone, Zone::Stack);
        assert!(!game.object_view(passage).tapped);
    }
}

#[test]
fn own_passage_uses_the_type_already_chosen_by_its_payer() {
    for p in [Player::P0, Player::P1] {
        let mut game = window(p);
        let passage = put(&mut game, p, "Multiversal Passage", Zone::Hand);
        act(&mut game, Action::PlayLand { card: passage });
        act(
            &mut game,
            Action::ChooseEntryValue {
                value: EntryChoiceValue::BasicLandType(BasicLandType::Island),
            },
        );
        act(&mut game, Action::ChooseEntryLife { pay: true });
        let life = game.state.players[p.index()].life;
        let source = game.object_ref(passage);
        let mut other_layer = game.clone();
        put(&mut other_layer, p.other(), "Food Fight", Zone::Battlefield);
        announce_spell(&mut other_layer, p, "Opt");
        hand_off_before_pricing(&mut other_layer);

        announce_spell(&mut game, p, "Opt");
        let (_, revision, id) = request(&game);
        let snapshot = game.snapshot();
        let protected = AutoTapOptions {
            protected_sources: vec![source],
            ..Default::default()
        };
        let plan = game.auto_pay_mana(p, revision, id, &protected).unwrap();
        assert_eq!(plan.status, AutoTapStatus::InsufficientSupportedMana);
        assert!(plan.actions.is_empty());
        assert_eq!(game.snapshot(), snapshot);
        assert_eq!(game.revision(), revision);

        let paid = verified_payment(&mut game, &Default::default());
        let blue = [0, 1, 0, 0, 0, 0];
        assert_eq!(
            paid.actions,
            [
                Action::TapGrantedMana {
                    card: passage,
                    grantor: source,
                    production: blue
                },
                Action::PayCosts { payment: blue }
            ]
        );
        assert_eq!(game.state.players[p.index()].life, life);
    }
}

#[test]
fn chosen_type_inventory_inspects_each_ready_source_once() {
    let p = Player::P0;
    for n in [1, 4, 8, 9] {
        let mut g = window(p);
        let mut island = 0;
        for i in 0..n {
            let id = put(&mut g, p, "Multiversal Passage", Zone::Battlefield);
            let kind = if i + 1 == n {
                island = id;
                BasicLandType::Island
            } else {
                BasicLandType::Forest
            };
            g.set_entry_value(g.object_ref(id), EntryChoiceValue::BasicLandType(kind));
        }
        announce_spell(&mut g, p, "Opt");
        if n == 9 {
            hand_off_before_pricing(&mut g);
            continue;
        }
        let (_, rev, attempt) = request(&g);
        Game::take_auto_tap_inventory_counts();
        Game::take_auto_tap_projection_count();
        let preview = g
            .plan_mana_payment(p, rev, attempt, &Default::default())
            .unwrap();
        assert_eq!(
            preview.status,
            AutoTapStatus::Completed,
            "{n} chosen land types"
        );
        assert_eq!(Game::take_auto_tap_inventory_counts(), (n, n));
        assert_eq!(Game::take_auto_tap_projection_count(), 1);
        assert_eq!(verified_payment(&mut g, &Default::default()), preview);
        assert!(g.object_view(island).tapped);
    }
}

#[test]
fn nonmana_max_speed_grants_leave_basic_taps_available() {
    // Hartford game 5. The Snare's counter ability and the card
    // already exiled with it have no bearing on a land's output.
    for (p, speed) in [(Player::P0, 3), (Player::P1, 4)] {
        for n in [1, 8, 9] {
            let mut g = window(p);
            let island = put(&mut g, p, "Island", Zone::Battlefield);
            let mut linked = Vec::new();
            for _ in 0..n {
                let snare = put(&mut g, p, "Perilous Snare", Zone::Battlefield);
                let captive = put(&mut g, p.other(), "Grizzly Bears", Zone::Exile);
                g.state.exile_links.push(ExileLink {
                    ability_origin: None,
                    source: g.object_ref(snare),
                    exiled: g.object_ref(captive),
                    return_zone: Zone::Battlefield,
                });
                linked.push((snare, captive));
            }
            g.state.players[p.index()].speed = speed;
            announce_spell(&mut g, p, "Opt");
            if n == 9 {
                hand_off_before_pricing(&mut g);
                continue;
            }
            let (_, revision, id) = request(&g);
            Game::take_auto_tap_inventory_counts();
            let plan = g
                .plan_mana_payment(p, revision, id, &Default::default())
                .unwrap();
            assert_eq!(plan.status, AutoTapStatus::Completed);
            assert_eq!(Game::take_auto_tap_inventory_counts(), (n + 1, 0));
            assert_eq!(
                plan.actions.first(),
                Some(&Action::TapMana { card: island })
            );
            assert_eq!(verified_payment(&mut g, &Default::default()), plan);
            for (snare, captive) in linked {
                assert!(!g.object_view(snare).tapped);
                assert_eq!(g.object_view(captive).zone, Zone::Exile);
            }
        }
    }
}

#[test]
fn max_speed_pricing_keeps_the_granted_ability_separate_from_the_printed_mana() {
    let p = Player::P0;
    for land in ["Avishkar Raceway", "Muraganda Raceway"] {
        let mut g = window(p);
        let id = put(&mut g, p, land, Zone::Battlefield);
        put(&mut g, p, "Forest", Zone::Battlefield);
        g.state.players[p.index()].speed = 4;
        announce_spell(&mut g, p, "Grizzly Bears");
        if land == "Muraganda Raceway" {
            // Max speed grants a real second mana ability here.
            hand_off_before_pricing(&mut g);
            assert!(
                g.legal_actions()
                    .iter()
                    .any(|row| matches!(row,Action::ActivateMana{card,ability:1,..} if *card==id))
            );
        } else {
            let paid = verified_payment(&mut g, &Default::default());
            assert_eq!(paid.payment, Some([0, 0, 0, 0, 1, 1]));
            assert!(g.object_view(id).tapped);
        }
    }
}

#[test]
fn missing_color_protected_source_or_wrong_actor_preserves_the_window() {
    let player = Player::P0;
    let mut game = window(player);
    put(&mut game, player, "Mountain", Zone::Battlefield);
    put(&mut game, player, "Plains", Zone::Battlefield);
    let island = put(&mut game, player, "Island", Zone::Battlefield);
    put(&mut game, player.other(), "Island", Zone::Battlefield);
    announce_spell(&mut game, player, "Narset, Jeskai Waymaster");
    let options = AutoTapOptions {
        protected_sources: vec![game.object_ref(island)],
        ..Default::default()
    };
    let (_, revision, announcement) = request(&game);
    let root = game.snapshot();
    assert!(matches!(
        game.plan_mana_payment(player.other(), revision, announcement, &options),
        Err(Error::WrongActor)
    ));
    assert!(
        game.auto_pay_mana(player, revision, announcement + 1, &options)
            .is_err()
    );
    let declined = game
        .auto_pay_mana(player, revision, announcement, &options)
        .unwrap();
    assert_eq!(declined.status, AutoTapStatus::InsufficientSupportedMana);
    assert!(declined.actions.is_empty());
    assert!(declined.payment.is_none());
    assert_eq!((game.snapshot(), game.revision()), (root, revision));
    // The same announcement remains usable after a declined recommendation.
    act(&mut game, Action::TapMana { card: island });
    verified_payment(&mut game, &options);
}

#[test]
fn double_blue_follow_up_remains_fundable_after_a_generic_spell() {
    for explicit in [false, true] {
        let mut game = window(Player::P0);
        let lands = ["Island", "Island", "Plains", "Mountain"]
            .map(|name| put(&mut game, Player::P0, name, Zone::Battlefield));
        if !explicit {
            put(&mut game, Player::P0, "Counterspell", Zone::Hand);
        }
        announce_spell(&mut game, Player::P0, "Boom Box");
        let options = AutoTapOptions {
            follow_up: explicit.then_some(ManaCost {
                colored: [0, 2, 0, 0, 0, 0],
                generic: 0,
            }),
            ..Default::default()
        };
        let result = verified_payment(&mut game, &options);
        assert_eq!(result.payment, Some([1, 0, 0, 1, 0, 0]));
        assert_eq!(
            lands.map(|id| game.object_view(id).tapped),
            [false, false, true, true]
        );
    }
}

#[test]
fn converge_uses_treasure_for_an_extra_color_and_preserves_it_with_a_land_alternative() {
    let player = Player::P0;
    for alternative in [false, true] {
        let mut game = window(player);
        game.state.players[0].mana = [5, 0, 0, 0, 0, 0];
        for land in ["Island", "Swamp", "Mountain"] {
            put(&mut game, player, land, Zone::Battlefield);
        }
        if alternative {
            put(&mut game, player, "Forest", Zone::Battlefield);
        }
        let treasure = game.state.objects.len() as CardId;
        game.create_tokens(player, super::treasure(), 1, false);
        assert!(game.object_view(treasure).has_subtype("Treasure"));
        let archaic = announce_spell(&mut game, player, "Rancorous Archaic");
        let result = verified_payment(&mut game, &AutoTapOptions::default());
        assert_eq!(result.payment, Some([1, 1, 1, 1, 1, 0]));
        assert_eq!(
            game.object_view(treasure).zone == Zone::Battlefield,
            alternative
        );
        settle(&mut game);
        assert_eq!(
            game.counter_count(archaic, rustmage::CounterKind::PlusOne),
            5
        );
    }
}

#[test]
fn variable_mana_creature_is_preserved_or_used_according_to_the_shortfall() {
    let player = Player::P0;
    for (floating, sick) in [(0, false), (1, false), (1, true)] {
        let mut game = window(player);
        game.state.players[0].mana[5] = floating;
        let archdruid = put(&mut game, player, "Elvish Archdruid", Zone::Battlefield);
        let elves = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
        game.state.objects[elves as usize].summoning_sick = sick;
        announce_spell(&mut game, player, "Bear Cub");
        verified_payment(&mut game, &AutoTapOptions::default());
        let need_archdruid = floating == 0 || sick;
        assert_eq!(game.object_view(archdruid).tapped, need_archdruid);
        assert_eq!(game.object_view(elves).tapped, !need_archdruid);
    }
}

#[test]
fn self_sacrifice_activations_pay_only_the_mana_they_cost() {
    for (name, player, paid, destination) in [
        ("Guerrilla Gorilla", Player::P0, false, Zone::Graveyard),
        ("Haywire Mite", Player::P1, true, Zone::Exile),
    ] {
        for permanent in ["Candy Trail", "Glorious Anthem"] {
            let mut game = window(player);
            let card = put(&mut game, player, name, Zone::Battlefield);
            let forest = put(&mut game, player, "Forest", Zone::Battlefield);
            let creatures = ["Gingerbrute", "Spirited Companion"]
                .map(|name| put(&mut game, player.other(), name, Zone::Battlefield));
            let announce = Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Default::default(),
            };
            assert!(!game.observe(player).actions.contains(&announce));
            reject(&mut game, announce.clone());

            let victim = put(&mut game, player.other(), permanent, Zone::Battlefield);
            let target = Target::Card(victim);
            let mut prohibited = game.clone();
            put(
                &mut prohibited,
                player.other(),
                "Yasharn, Implacable Earth",
                Zone::Battlefield,
            );
            assert!(!prohibited.observe(player).actions.contains(&announce));
            reject(&mut prohibited, announce.clone());

            let mut blocked = game.clone();
            if paid {
                blocked.state.objects[forest as usize].tapped = true;
            } else {
                blocked.state.step = Step::Upkeep;
                let direct = Action::Activate {
                    card,
                    ability: 0,
                    target: Some(target),
                    payment: [0; 6],
                    counter_payment: Default::default(),
                };
                assert!(game.observe(player).actions.contains(&direct));
                reject(&mut prohibited, direct.clone());
                reject(&mut blocked, direct.clone());
                let mut immediate = game.clone();
                act(&mut immediate, direct);
                assert_eq!(immediate.object_view(card).zone, Zone::Graveyard);
                assert!(!immediate.object_view(forest).tapped);
                settle(&mut immediate);
                assert_eq!(immediate.object_view(victim).zone, destination);
            }
            assert!(!blocked.observe(player).actions.contains(&announce));
            reject(&mut blocked, announce.clone());
            let view = game.observe(player);
            let index = view.actions.iter().position(|a| a == &announce).unwrap();
            game.apply_index(player, view.revision, index).unwrap();
            for creature in creatures {
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(creature),
                    },
                );
            }
            assert!(
                game.legal_actions()
                    .contains(&Action::ChooseTarget { target })
            );
            act(&mut game, Action::ChooseTarget { target });
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            }

            let result = verified_payment(&mut game, &AutoTapOptions::default());
            let mut expected = Vec::new();
            let mut payment = [0; 6];
            if paid {
                expected.push(Action::TapMana { card: forest });
                payment[4] = 1;
            }
            expected.push(Action::PayCosts { payment });
            assert_eq!(result.actions, expected);
            assert_eq!(game.object_view(forest).tapped, paid);
            assert_eq!(game.state.players[player.index()].mana, [0; 6]);
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
            assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
            settle(&mut game);
            assert_eq!(game.object_view(victim).zone, destination);
            // The Mite's death trigger still resolves normally.
            assert_eq!(
                game.state.players[player.index()].life,
                if paid { 22 } else { 20 }
            );
        }
    }
}

#[test]
fn artifact_activation_reserves_its_own_tap_and_accepts_another_restricted_rock() {
    let player = Player::P1;
    let mut game = window(player);
    let vault = put(&mut game, player, "Isolinear Processor", Zone::Battlefield);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let activate = Action::AnnounceActivate {
        card: vault,
        ability: 1,
        counter_payment: Default::default(),
    };
    reject(&mut game, activate.clone());
    let other = put(&mut game, player, "Isolinear Processor", Zone::Battlefield);
    act(&mut game, activate);
    let options = AutoTapOptions {
        protected_sources: vec![game.object_ref(other)],
        ..Default::default()
    };
    let root = game.snapshot();
    let (actor, rev, id) = request(&game);
    let result = game.auto_pay_mana(actor, rev, id, &options).unwrap();
    assert_eq!(result.status, AutoTapStatus::InsufficientSupportedMana);
    assert!(result.actions.is_empty() && result.payment.is_none());
    assert_eq!(game.snapshot(), root);
    assert_eq!(game.revision(), rev);
    verified_payment(&mut game, &AutoTapOptions::default());
    assert!(
        [vault, forest, other]
            .iter()
            .all(|&id| game.object_view(id).tapped)
    );
}

#[test]
fn generic_cost_uses_the_painless_colorless_mode() {
    let player = Player::P0;
    let mut game = window(player);
    let town = put(&mut game, player, "Starting Town", Zone::Battlefield);
    game.state.players[0].mana[0] = 1;
    announce_spell(&mut game, player, "Boom Box");
    let life = game.state.players[0].life;
    let paid = verified_payment(&mut game, &AutoTapOptions::default());
    assert_eq!(paid.payment, Some([1, 0, 0, 0, 0, 1]));
    assert_eq!(game.state.players[0].life, life);
    assert!(game.object_view(town).tapped);
}

#[test]
fn a_three_color_activation_only_spends_treasure_when_it_improves_the_payment() {
    for (allow_treasure, third_land) in [(false, false), (true, false), (true, true)] {
        let payer = Player::P0;
        let mut game = window(payer);
        let source = put(&mut game, payer, "Intrepid Tenderfoot", Zone::Battlefield);
        let treasure = game.state.objects.len() as CardId;
        game.create_tokens(payer, super::treasure(), 1, false);
        game.state.players[0].mana = [2, 1, 0, 0, 0, 0];
        if third_land {
            put(&mut game, payer, "Forest", Zone::Battlefield);
        }
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Default::default(),
            },
        );
        let options = AutoTapOptions {
            prefer_distinct_colors: 3,
            allow_treasure,
            ..Default::default()
        };
        let paid = verified_payment(&mut game, &options).payment.unwrap();
        assert_eq!(
            paid[..5].iter().filter(|&&n| n > 0).count(),
            if allow_treasure || third_land { 3 } else { 2 }
        );
        assert_eq!(
            game.object_view(treasure).zone == Zone::Battlefield,
            !allow_treasure || third_land
        );
    }
}

#[test]
fn decisions_use_the_controlled_payers_mana_and_ignore_concealed_cards() {
    let payer = Player::P1;
    let controller = payer.other();
    let mut game = window(payer);
    let hidden = put(&mut game, payer, "Counterspell", Zone::Library);
    let controller_land = put(&mut game, controller, "Plains", Zone::Battlefield);
    put(&mut game, payer, "Island", Zone::Battlefield);
    put(&mut game, payer, "Island", Zone::Battlefield);
    put(&mut game, payer, "Mountain", Zone::Battlefield);
    game.schedule_player_control(payer, controller, false);
    game.begin_player_control_turn();
    announce_spell(&mut game, payer, "Boom Box");
    assert_eq!(game.actor(), Some(controller));
    let mut different_secret = game.clone();
    different_secret.state.objects[hidden as usize].card = rustmage::Card::Mountain;
    assert_eq!(
        serde_json::to_value(game.observe(controller)).unwrap(),
        serde_json::to_value(different_secret.observe(controller)).unwrap()
    );
    let (actor, rev, id) = request(&game);
    let options = AutoTapOptions::default();
    let a = game.plan_mana_payment(actor, rev, id, &options).unwrap();
    let b = different_secret
        .plan_mana_payment(actor, rev, id, &options)
        .unwrap();
    assert_eq!(a.actions, b.actions);
    assert_eq!(a.payment, b.payment);
    verified_payment(&mut game, &options);
    assert!(!game.object_view(controller_land).tapped);
}

#[test]
fn spends_treasure_provenance_from_a_matching_floating_lot() {
    let payer = Player::P0;
    let mut game = window(payer);
    put(&mut game, payer, "Smaug, Wicked Worm", Zone::Battlefield);
    let island = put(&mut game, payer, "Island", Zone::Battlefield);
    act(&mut game, Action::TapMana { card: island });
    let treasure = game.state.objects.len() as CardId;
    game.create_tokens(payer, super::treasure(), 1, false);
    choose(&mut game, |a| {
        matches!(a, Action::ActivateMana {card, production, ..}
        if *card == treasure && *production == [0, 1, 0, 0, 0, 0])
    });
    let spell = announce_spell(&mut game, payer, "Spectral Sailor");
    let plan = verified_payment(&mut game, &AutoTapOptions::default());
    assert!(
        plan.actions
            .iter()
            .any(|a| matches!(a, Action::ChooseManaLotSpend { .. }))
    );
    assert!(
        game.state
            .stack
            .iter()
            .find(|s| s.source.is_some_and(|source| source.id == spell))
            .unwrap()
            .cast
            .unwrap()
            .treasure_mana_spent
    );
    assert_eq!(game.state.players[0].mana, [0, 1, 0, 0, 0, 0]);
}

#[test]
fn exact_allocation_can_be_outside_the_indexed_representatives() {
    let payer = Player::P0;
    let mut game = window(payer);
    game.state.players[0].mana = [5; 6];
    announce_spell(&mut game, payer, "Rancorous Archaic");
    let payment = [1, 1, 1, 1, 1, 0];
    assert!(game.mana_payment_domain().unwrap().contains(payment));
    assert!(!game.legal_actions().contains(&Action::PayCosts { payment }));
    let plan = verified_payment(&mut game, &AutoTapOptions::default());
    assert_eq!(plan.payment, Some(payment));
}

// The whole public request includes validating the returned trace. Counting
// just the inventory scan or just recursive search misses quadratic replays.
#[test]
fn a_shared_work_limit_leaves_raw_choices_and_payment_state_intact() {
    let p = Player::P0;
    let mut game = window(p);
    let first = put(&mut game, p, "Forest", Zone::Battlefield);
    put(&mut game, p, "Forest", Zone::Battlefield);
    let card = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    let root = game.snapshot();
    let choices = game.legal_action_space();
    assert!(!choices.manual_actions);
    Game::limit_next_legality_check(0);
    let partial = game.legal_action_space();
    assert!(partial.manual_actions && choices.choices.starts_with(&partial.choices));
    assert!(!partial.choices.contains(&Action::AnnounceCast { card }));
    assert_eq!(game.snapshot(), root);
    let mut branch = game.clone();
    branch.apply(p, Action::TapMana { card: first }).unwrap();
    assert!(branch.state.objects[first as usize].tapped);

    game.apply(p, Action::AnnounceCast { card }).unwrap();
    let (_, revision, id) = request(&game);
    let before = game.snapshot();
    let options = AutoTapOptions::default();
    Game::limit_next_legality_check(0);
    let plan = game.plan_mana_payment(p, revision, id, &options).unwrap();
    assert_eq!(plan.status, AutoTapStatus::NeedsDecision);
    assert!(plan.actions.is_empty() && plan.payment.is_none());
    Game::limit_next_legality_check(0);
    assert_eq!(game.auto_pay_mana(p, revision, id, &options), Ok(plan));
    assert_eq!(game.snapshot(), before);
    assert_eq!(game.revision(), revision);
    verified_payment(&mut game, &options);
}

#[test]
fn preview_and_commit_do_not_solve_every_remaining_suffix() {
    use rustmage_core::engine::funding::planner::{
        TEST_PAYMENT_PROJECTIONS,
        units::{TEST_UNIT_ALLOCATIONS, TEST_UNIT_STEPS},
    };
    let reset = || {
        Game::take_auto_tap_inventory_counts();
        Game::take_auto_tap_projection_count();
        TEST_PAYMENT_PROJECTIONS.set(0);
        TEST_UNIT_ALLOCATIONS.set(0);
        TEST_UNIT_STEPS.set(0);
    };
    for (lands, needed) in [
        (4, 4),
        (8, 8),
        (11, 11),
        (12, 12),
        (16, 16),
        (32, 32),
        (64, 64),
        // Keep the payment fixed across the large-board fast path.
        (64, 2),
        (1024, 2),
        (2048, 2),
        (4096, 2),
    ] {
        let player = Player::P0;
        let mut game = window(player);
        let first = put(&mut game, player, "Forest", Zone::Battlefield);
        for _ in 1..lands {
            put(&mut game, player, "Forest", Zone::Battlefield);
        }
        if needed == 2 {
            announce_spell(&mut game, player, "Grizzly Bears");
        } else {
            announce_spell(&mut game, player, "Nature's Rhythm");
            act(&mut game, Action::ChooseX { value: needed - 2 });
        }
        let revision = game.revision();
        let id = game.attempt_view(player).unwrap().attempt_id;
        let root = game.snapshot();
        let options = AutoTapOptions::default();
        let check = || {
            assert_eq!(Game::take_auto_tap_inventory_counts().0, lands);
            // One projection and one check against the executing branch.
            let expected = if needed >= 12 { 0 } else { 2 * needed as usize };
            assert_eq!(Game::take_auto_tap_projection_count(), expected);
            assert_eq!(TEST_PAYMENT_PROJECTIONS.get(), 0, "{lands} lands");
            assert_eq!(TEST_UNIT_STEPS.get(), 0, "{lands} lands");
            assert_eq!(TEST_UNIT_ALLOCATIONS.get(), 0, "{lands} lands");
        };
        reset();
        let start = std::time::Instant::now();
        let plan = game
            .plan_mana_payment(player, revision, id, &options)
            .unwrap();
        eprintln!(
            "auto-tap lands={lands} needed={needed} preview={:?} status={:?}",
            start.elapsed(),
            plan.status
        );
        check();
        assert_eq!(game.snapshot(), root);
        reset();
        let limited = game.auto_pay_mana_with_limit(player, revision, id, &options, 0);
        check();
        assert_eq!(game.snapshot(), root);
        assert_eq!(game.revision(), revision);
        reset();
        assert_eq!(
            game.auto_pay_mana(player, revision, id, &options).unwrap(),
            plan
        );
        check();
        if needed >= 12 {
            assert_eq!(plan.status, AutoTapStatus::NeedsDecision);
            assert!(plan.actions.is_empty() && plan.payment.is_none());
            assert_eq!(limited.unwrap(), plan);
            assert_eq!(game.snapshot(), root);
            assert_eq!(game.revision(), revision);
            // The caller can still take an ordinary step on the same attempt.
            act(&mut game, Action::TapMana { card: first });
            assert_eq!(game.attempt_view(player).unwrap().attempt_id, id);
            if needed == 12 {
                // The same attempt is now within the automatic trace limit.
                let resumed = game
                    .auto_pay_mana(player, game.revision(), id, &options)
                    .unwrap();
                assert_eq!(resumed.status, AutoTapStatus::Completed);
                assert_eq!(resumed.actions.len(), 12);
            }
        } else {
            assert_eq!(plan.status, AutoTapStatus::Completed);
            assert_eq!(plan.actions.len(), needed as usize + 1);
            assert_eq!(limited, Err(Error::StepLimitExceeded));
            assert_eq!(game.revision(), revision + u64::from(needed) + 1);
        }
    }
}

fn hand_off_before_pricing(game: &mut Game) {
    let p = game.actor().unwrap();
    let attempt = game.attempt_view(p).unwrap().attempt_id;
    let revision = game.revision();
    let root = game.snapshot();
    Game::take_auto_tap_inventory_counts();
    Game::take_auto_tap_projection_count();
    let opt = AutoTapOptions::default();
    let plan = game.plan_mana_payment(p, revision, attempt, &opt).unwrap();
    assert_eq!(plan.status, AutoTapStatus::NeedsDecision);
    assert!(plan.actions.is_empty() && plan.payment.is_none());
    assert_eq!(game.auto_pay_mana(p, revision, attempt, &opt), Ok(plan));
    assert_eq!(game.revision(), revision);
    assert_eq!(game.snapshot(), root);
    assert_eq!(Game::take_auto_tap_inventory_counts(), (0, 0));
    assert_eq!(Game::take_auto_tap_projection_count(), 0);
}

#[test]
fn copy_mana_cannot_expand_one_lot_into_a_trigger_per_unit_during_preview() {
    let p = Player::P0;
    let mut game = window(p);
    let goggles = put(&mut game, p, "Pyromancer's Goggles", Zone::Battlefield);
    // The pool has one tagged lot regardless of the number of multipliers.
    for _ in 0..2 {
        put(&mut game, p, "Nyxbloom Ancient", Zone::Battlefield);
    }
    choose(
        &mut game,
        |a| matches!(a, Action::AnnounceMana {card, ..} if *card == goggles),
    );
    pay(&mut game);
    let red = [0, 0, 0, 9, 0, 0];
    assert_eq!(game.state.players[0].mana, red);
    assert_eq!(game.mana_lots(p).len(), 1);
    announce_spell(&mut game, p, "Volcanic Geyser");
    act(&mut game, Action::ChooseX { value: 7 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let (_, revision, id) = request(&game);
    let root = game.snapshot();
    let options = AutoTapOptions::default();
    let plan = game.plan_mana_payment(p, revision, id, &options).unwrap();
    assert_eq!(plan.status, AutoTapStatus::NeedsDecision);
    assert!(plan.actions.is_empty() && plan.payment.is_none());
    assert_eq!(game.auto_pay_mana(p, revision, id, &options), Ok(plan));
    assert_eq!(game.snapshot(), root);
    assert_eq!(game.revision(), revision);
    // Manual payment still creates all nine distinct copy triggers.
    act(&mut game, Action::PayCosts { payment: red });
    let state = &game.state;
    let triggers = state
        .pending_triggers
        .iter()
        .chain(&state.ordering_triggers)
        .chain(&state.stack)
        .filter(|t| t.copy_event.is_some() && t.source.is_some_and(|s| s.id == goggles))
        .count();
    assert_eq!(triggers, 9);
}

#[test]
fn an_activation_with_a_counter_cost_cannot_start_an_automatic_placement() {
    let p = Player::P0;
    let mut game = window(p);
    let tome = put(&mut game, p, "Mazemind Tome", Zone::Battlefield);
    let payment = [0, 0, 0, 0, 0, 2];
    game.state.players[0].mana = payment;
    act(
        &mut game,
        Action::AnnounceActivate {
            card: tome,
            ability: 1,
            counter_payment: Default::default(),
        },
    );
    hand_off_before_pricing(&mut game);
    act(&mut game, Action::PayCosts { payment });
    assert_eq!(
        game.counter_count(tome, rustmage_core::cards::CounterKind::Page),
        1
    );
}

#[test]
fn convoke_before_choosing_contributors_stays_manual_on_a_large_basic_board() {
    let p = Player::P0;
    let blue = [0, 4, 0, 0, 0, 0];
    for floating in [false, true] {
        let mut game = window(p);
        let islands: Vec<_> = (0..40)
            .map(|_| put(&mut game, p, "Island", Zone::Battlefield))
            .collect();
        if floating {
            game.state.players[0].mana = blue;
        }
        announce_spell(&mut game, p, "Meeting of Minds");
        // No convoke selection frame exists yet. Building a funding world
        // here would still have to retain every potential contributor.
        hand_off_before_pricing(&mut game);
        if !floating {
            for &card in &islands[..4] {
                act(&mut game, Action::TapMana { card });
            }
        }
        act(&mut game, Action::PayCosts { payment: blue });
    }
}

#[test]
fn selected_evidence_stays_manual_even_with_a_prefunded_payment() {
    let p = Player::P0;
    let green = [0, 0, 0, 0, 1, 0];
    for floating in [false, true] {
        let mut game = window(p);
        let first = put(&mut game, p, "Forest", Zone::Battlefield);
        for _ in 1..40 {
            put(&mut game, p, "Forest", Zone::Battlefield);
        }
        if floating {
            game.state.players[0].mana = green;
        }
        let evidence =
            ["Gigantosaurus", "Shivan Dragon"].map(|name| put(&mut game, p, name, Zone::Graveyard));
        announce_spell(&mut game, p, "Analyze the Pollen");
        act(&mut game, Action::ChooseCollectEvidence { collect: true });
        for card in evidence {
            let object = game.object_ref(card);
            act(&mut game, Action::ChooseEvidence { object });
        }
        act(&mut game, Action::FinishEvidence);
        hand_off_before_pricing(&mut game);
        if !floating {
            act(&mut game, Action::TapMana { card: first });
        }
        act(&mut game, Action::PayCosts { payment: green });
        for card in evidence {
            assert_eq!(game.object_view(card).zone, Zone::Exile);
        }
    }
}

#[test]
fn a_large_graveyard_filter_payment_is_separate_from_the_later_spell() {
    let p = Player::P0;
    let mut game = window(p);
    let first = put(&mut game, p, "Island", Zone::Battlefield);
    for _ in 1..40 {
        put(&mut game, p, "Island", Zone::Battlefield);
    }
    let lantern = put(&mut game, p, "Jack-o'-Lantern", Zone::Graveyard);
    let discard = put(&mut game, p, "Mountain", Zone::Hand);
    let spell = put(&mut game, p, "Electric Revelation", Zone::Hand);
    let cast = Action::AnnounceCast { card: spell };
    reject(&mut game, cast.clone());
    act(
        &mut game,
        Action::AnnounceMana {
            card: lantern,
            ability: 1,
            counter_payment: Default::default(),
            production: [0, 0, 0, 1, 0, 0],
        },
    );
    let attempt = game.attempt_view(p).unwrap();
    assert_eq!(attempt.parent_attempt_id, None);
    assert_eq!(attempt.locked_cost.unwrap().generic, 1);
    act(&mut game, Action::TapMana { card: first });
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 1, 0, 0]);
    act(&mut game, cast);
    let object = game.object_ref(discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    let next = game.attempt_view(p).unwrap();
    assert!(next.parent_attempt_id.is_none());
    assert_ne!(next.attempt_id, attempt.attempt_id);
    hand_off_before_pricing(&mut game);
}

#[test]
fn multiple_selectable_tap_bonuses_stop_before_branch_execution() {
    let p = Player::P0;
    let mut game = window(p);
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    for _ in 0..2 {
        let aura = put(&mut game, p, "Glittering Frost", Zone::Battlefield);
        game.state.objects[aura as usize].attached_to = Some(game.object_ref(forest));
    }
    announce_spell(&mut game, p, "Llanowar Elves");
    // A full white pool makes the first bonus allocation fail. Looking for
    // another one would explore combinations of the Auras' independent choices.
    game.state.players[0].mana[0] = u32::MAX;
    let id = game.attempt_view(p).unwrap().attempt_id;
    let revision = game.revision();
    let root = game.snapshot();
    Game::take_auto_tap_projection_count();
    let plan = game
        .auto_pay_mana(p, revision, id, &AutoTapOptions::default())
        .unwrap();
    assert_eq!(plan.status, AutoTapStatus::NeedsDecision);
    assert_eq!(game.snapshot(), root);
    assert_eq!(game.revision(), revision);
    // At most the proposed tap. Never validate a second time in the live branch.
    assert!(Game::take_auto_tap_projection_count() <= 1);
    act(&mut game, Action::TapMana { card: forest });
    for _ in 0..2 {
        act(
            &mut game,
            Action::ChooseMana {
                production: [0, 1, 0, 0, 0, 0],
            },
        );
    }
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
}

#[test]
fn oversized_other_zones_hand_off_before_pricing_any_source() {
    let p = Player::P0;
    let mut game = window(p);
    for _ in 0..257 {
        put(&mut game, p.other(), "Island", Zone::Library);
    }
    let first = put(&mut game, p, "Forest", Zone::Battlefield);
    put(&mut game, p, "Forest", Zone::Battlefield);
    announce_spell(&mut game, p, "Grizzly Bears");
    let (_, revision, attempt) = request(&game);
    let root = game.snapshot();
    Game::take_auto_tap_inventory_counts();
    Game::take_auto_tap_projection_count();
    let options = AutoTapOptions::default();
    let plan = game
        .plan_mana_payment(p, revision, attempt, &options)
        .unwrap();
    assert_eq!(plan.status, AutoTapStatus::NeedsDecision);
    assert!(plan.actions.is_empty() && plan.payment.is_none());
    assert_eq!(game.auto_pay_mana(p, revision, attempt, &options), Ok(plan));
    assert_eq!(Game::take_auto_tap_inventory_counts(), (0, 0));
    assert_eq!(Game::take_auto_tap_projection_count(), 0);
    assert_eq!(game.revision(), revision);
    assert_eq!(game.snapshot(), root);
    act(&mut game, Action::TapMana { card: first });
}

#[test]
fn graveyard_cards_do_not_take_the_place_of_active_mana_sources() {
    // This one creature makes the board different from the all-basic exception.
    // Exercise the last allowed permanent and the last outside object, including
    // the spell on the stack. Keep a raw payment available past either boundary.
    let p = Player::P0;
    for (permanents, graveyard, supported) in [
        (18, 14, true),
        (18, 15, true),
        (32, 63, true),
        (33, 0, false),
        (18, 64, false),
    ] {
        let mut game = window(p);
        let first = put(&mut game, p, "Forest", Zone::Battlefield);
        for _ in 2..permanents {
            put(&mut game, p, "Forest", Zone::Battlefield);
        }
        put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        for _ in 0..graveyard {
            put(&mut game, p, "Goblin Piker", Zone::Graveyard);
        }
        let spell = announce_spell(&mut game, p, "Llanowar Elves");
        let (_, revision, attempt) = request(&game);
        let root = game.snapshot();
        let options = AutoTapOptions::default();
        Game::take_auto_tap_inventory_counts();
        Game::take_auto_tap_projection_count();
        let plan = game
            .plan_mana_payment(p, revision, attempt, &options)
            .unwrap();
        assert_eq!(game.snapshot(), root);
        assert_eq!(game.revision(), revision);
        assert!(Game::take_auto_tap_inventory_counts().0 <= permanents);
        assert!(Game::take_auto_tap_projection_count() <= 2);
        let tap = Action::TapMana { card: first };
        let pay = Action::PayCosts {
            payment: [0, 0, 0, 0, 1, 0],
        };
        if supported {
            assert_eq!(
                plan.status,
                AutoTapStatus::Completed,
                "{permanents} permanents and {graveyard} in graveyard"
            );
            assert_eq!(plan.actions, [tap, pay]);
            assert_eq!(verified_payment(&mut game, &options), plan);
        } else {
            assert_eq!(plan.status, AutoTapStatus::NeedsDecision);
            assert!(plan.actions.is_empty() && plan.payment.is_none());
            assert_eq!(game.auto_pay_mana(p, revision, attempt, &options), Ok(plan));
            assert_eq!(game.snapshot(), root);
            act(&mut game, tap);
            act(&mut game, pay);
        }
        assert_eq!(game.object_view(spell).zone, Zone::Stack);
        assert!(game.object_view(first).tapped);
    }
}

#[test]
fn preview_is_deterministic_on_a_crowded_jeskai_board() {
    let payer = Player::P0;
    let mut game = window(payer);
    for _ in 0..8 {
        for name in ["Stomping Ground", "Steam Vents", "Azorius Guildgate"] {
            put(&mut game, payer, name, Zone::Battlefield);
        }
    }
    announce_spell(&mut game, payer, "Narset, Jeskai Waymaster");
    let (_, revision, announcement_id) = request(&game);
    let options = AutoTapOptions::default();
    let first = game
        .plan_mana_payment(payer, revision, announcement_id, &options)
        .unwrap();
    assert_eq!(first.status, AutoTapStatus::Completed);
    assert_eq!(first.actions.len(), 4);
    let second = game
        .plan_mana_payment(payer, revision, announcement_id, &options)
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(game.revision(), revision);
}

#[test]
fn unrelated_static_abilities_leave_mana_discovery_available_on_a_crowded_board() {
    let payer = Player::P0;
    for count in [4, 16, 64] {
        let mut game = window(payer);
        for _ in 0..count {
            put(&mut game, payer, "Island", Zone::Battlefield);
            put(&mut game, payer, "Death Baron", Zone::Battlefield);
        }
        // The spell is fundable. Reserving its sole green source forces a
        // full inventory scan without committing any automatic taps.
        let forest = put(&mut game, payer, "Forest", Zone::Battlefield);
        announce_spell(&mut game, payer, "Bear Cub");
        let options = AutoTapOptions {
            protected_sources: vec![game.object_ref(forest)],
            ..Default::default()
        };
        let root = game.snapshot();
        Game::take_auto_tap_inventory_counts();
        let (_, rev, id) = request(&game);
        game.legal_actions();
        assert_eq!(Game::take_auto_tap_inventory_counts(), (0, 0));
        let plan = game.plan_mana_payment(payer, rev, id, &options).unwrap();
        assert_eq!(plan.status, AutoTapStatus::InsufficientSupportedMana);
        assert!(plan.actions.is_empty());
        let (visited, expensive) = Game::take_auto_tap_inventory_counts();
        assert!((count..=2 * count).contains(&visited));
        assert_eq!(expensive, 0);
        assert_eq!(game.snapshot(), root);
    }
}

#[test]
fn only_a_tap_that_releases_a_linked_card_needs_a_decision() {
    let p = Player::P0;
    for releases in [false, true] {
        let mut game = window(p);
        let prison = put(&mut game, p, "Banishing Light", Zone::Battlefield);
        put(
            &mut game,
            p.other(),
            "Ertha Jo, Frontier Mentor",
            Zone::Battlefield,
        );
        let captive = put(&mut game, p.other(), "Grizzly Bears", Zone::Exile);
        let treasure = game.state.objects.len() as CardId;
        game.create_tokens(p, super::treasure(), 1, false);
        let source = if releases { treasure } else { prison };
        game.state.exile_links.push(ExileLink {
            ability_origin: None,
            source: game.object_ref(source),
            exiled: game.object_ref(captive),
            return_zone: Zone::Battlefield,
        });
        announce_spell(&mut game, p, "Spectral Sailor");
        let options = AutoTapOptions::default();
        if releases {
            let (_, rev, id) = request(&game);
            let before = game.snapshot();
            let plan = game.plan_mana_payment(p, rev, id, &options).unwrap();
            assert_eq!(plan.status, AutoTapStatus::NeedsDecision);
            assert!(plan.actions.is_empty());
            assert_eq!(game.auto_pay_mana(p, rev, id, &options).unwrap(), plan);
            assert_eq!(game.snapshot(), before);
            assert_eq!(game.revision(), rev);
            choose(&mut game, |a| {
                matches!(a,
                    Action::ActivateMana {card, production, ..}
                    if *card == treasure && *production == [0, 1, 0, 0, 0, 0]
                )
            });
            assert_eq!(game.object_view(captive).zone, Zone::Battlefield);
        }
        verified_payment(&mut game, &options);
        assert_eq!(
            game.object_view(captive).zone,
            if releases {
                Zone::Battlefield
            } else {
                Zone::Exile
            }
        );
    }
}

#[test]
fn a_filter_cannot_spend_a_future_graveyard_payment() {
    let p = Player::P0;
    let mut game = window(p);
    let shores = put(&mut game, p, "Unknown Shores", Zone::Battlefield);
    let tender = put(&mut game, p, "Molt Tender", Zone::Battlefield);
    let fuel = put(&mut game, p, "Island", Zone::Graveyard);
    game.state.players[0].mana = [1, 0, 0, 0, 1, 0];
    let spell = put(&mut game, p, "Nyxborn Courser", Zone::Hand);
    let cast = Action::AnnounceCast { card: spell };
    reject(&mut game, cast.clone());
    let white = [1, 0, 0, 0, 0, 0];
    let green = [0, 0, 0, 0, 1, 0];
    act(
        &mut game,
        Action::AnnounceMana {
            card: shores,
            ability: 1,
            counter_payment: Default::default(),
            production: white,
        },
    );
    assert!(game.attempt_view(p).unwrap().parent_attempt_id.is_none());
    let manual = Action::AnnounceMana {
        card: tender,
        ability: 1,
        counter_payment: Default::default(),
        production: green,
    };
    reject(&mut game, manual.clone());
    act(&mut game, Action::PayCosts { payment: green });
    reject(&mut game, cast.clone());
    act(&mut game, manual);
    let object = game.object_ref(fuel);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(fuel).zone, Zone::Exile);
    act(&mut game, cast);
    verified_payment(&mut game, &AutoTapOptions::default());
}

#[test]
fn filter_spending_before_cast_preserves_independent_attempts_and_restore() {
    let p = Player::P0;
    let mut game = window(p);
    let shores = put(&mut game, p, "Unknown Shores", Zone::Battlefield);
    let white = [1, 0, 0, 0, 0, 0];

    // The player is responsible for preserving white for the future spell.
    game.state.players[0].mana = [1, 0, 0, 1, 1, 0];
    let spell = put(&mut game, p, "Nyxborn Courser", Zone::Hand);
    let cast = Action::AnnounceCast { card: spell };
    reject(&mut game, cast.clone());
    let open = game.snapshot();
    let child_action = Action::AnnounceMana {
        card: shores,
        ability: 1,
        counter_payment: Default::default(),
        production: white,
    };
    act(&mut game, child_action.clone());
    let child = game.observe(p).attempt.unwrap();
    assert!(child.parent_attempt_id.is_none());
    assert_eq!(child.locked_cost.unwrap().generic, 1);
    assert!(game.observe(p.other()).attempt.is_none());
    assert!(game.observe(p.other()).payment_request.is_none());
    assert!(game.observe(p).last_attempt_outcome.is_none());
    let before = game.snapshot();
    let rev = game.revision();
    let options = AutoTapOptions::default();
    let mut wrong_color = game.clone();
    act(&mut wrong_color, Action::PayCosts { payment: white });
    reject(&mut wrong_color, cast.clone());
    assert_eq!(
        game.auto_pay_mana(p, rev, child.attempt_id + 1, &options),
        Err(Error::StaleRevision)
    );
    assert_eq!(
        game.auto_pay_mana_with_limit(p, rev, child.attempt_id, &options, 0),
        Err(Error::StepLimitExceeded)
    );
    assert_eq!(game.snapshot(), before);
    assert_eq!(game.revision(), rev);
    let mut manual = game.clone();
    let result = verified_payment(&mut game, &options);
    assert!(result.payment.is_some());
    act(
        &mut manual,
        Action::PayCosts {
            payment: result.payment.unwrap(),
        },
    );
    assert_eq!(game.snapshot(), manual.snapshot());
    let resumed = game.observe(p);
    assert!(resumed.attempt.is_none());
    let receipt = resumed.last_attempt_outcome.unwrap();
    assert_eq!(receipt.attempt_id, child.attempt_id);
    assert_eq!(receipt.outcome, AttemptOutcome::Completed);
    assert!(game.observe(p.other()).last_attempt_outcome.is_none());
    if result.payment == Some(white) {
        // A standalone filter has no instruction to preserve white.
        reject(&mut game, cast.clone());
        game.restore(&before).unwrap();
        act(
            &mut game,
            Action::PayCosts {
                payment: [0, 0, 0, 1, 0, 0],
            },
        );
    }
    act(&mut game, cast);
    let parent = game.observe(p).attempt.unwrap();
    assert_ne!(parent.attempt_id, child.attempt_id);
    assert_eq!(parent.stage, AttemptStage::GenerateMana);
    assert_eq!(parent.context, Some(game.observe(p).announcing.unwrap().id));
    assert_eq!(parent.locked_cost.unwrap().colored, [2, 0, 0, 0, 0, 0]);
    assert!(parent.parent_attempt_id.is_none());
    verified_payment(&mut game, &options);
    assert_eq!(
        game.observe(p).last_attempt_outcome.unwrap().attempt_id,
        parent.attempt_id
    );

    game.restore(&open).unwrap();
    assert!(game.observe(p).attempt.is_none());
    assert!(game.observe(p).last_attempt_outcome.is_none());
    act(&mut game, child_action);
    assert_eq!(game.observe(p).attempt, Some(child));
    assert_eq!(
        game.auto_pay_mana(p, rev, child.attempt_id, &options),
        Err(Error::StaleRevision)
    );
}

#[test]
fn reversal_reports_only_the_payers_failed_attempt() {
    use rustmage_core::engine::cast_rollback::CastRollback;
    let p = Player::P1;
    let mut game = window(p);
    let island = put(&mut game, p, "Island", Zone::Battlefield);
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    // Exercise the foreign-choice failure checkpoint as in decision_payments.
    game.state.cast_rollback = Some(Box::new(CastRollback::new(game.state.clone(), p, spell)));
    act(&mut game, Action::AnnounceCast { card: spell });
    let root = game.observe(p).attempt.unwrap();
    act(&mut game, Action::TapMana { card: island });
    game.finish_cast_rollback(false);
    let recovering = game.observe(p);
    let attempt = recovering.attempt.unwrap();
    assert_eq!(attempt.attempt_id, root.attempt_id);
    assert_eq!(attempt.stage, AttemptStage::Recover);
    assert!(attempt.locked_cost.is_none());
    assert_eq!(
        recovering.last_attempt_outcome.unwrap().outcome,
        AttemptOutcome::Recovering
    );
    assert!(game.observe(p.other()).attempt.is_none());
    assert!(game.observe(p.other()).last_attempt_outcome.is_none());
    let snapshot = game.snapshot();
    let decline = game
        .auto_pay_mana(p, recovering.revision, root.attempt_id, &Default::default())
        .unwrap();
    assert_eq!(decline.status, AutoTapStatus::NeedsDecision);
    assert!(decline.actions.is_empty());
    assert_eq!(game.snapshot(), snapshot);
    assert_eq!(game.revision(), recovering.revision);
    for keep in [false, true] {
        game.restore(&snapshot).unwrap();
        act(&mut game, Action::ChooseManaRollback { keep });
        let view = game.observe(p);
        assert!(view.attempt.is_none());
        let receipt = view.last_attempt_outcome.unwrap();
        assert_eq!(receipt.attempt_id, root.attempt_id);
        assert_eq!(receipt.outcome, AttemptOutcome::Failed);
        assert!(game.observe(p.other()).last_attempt_outcome.is_none());
        assert_eq!(game.object_view(island).tapped, keep);
        assert_eq!(game.object_view(spell).zone, Zone::Hand);
        assert_eq!(game.actor(), Some(p));
        act(&mut game, Action::AnnounceCast { card: spell });
        let retry = game.observe(p);
        assert!(retry.last_attempt_outcome.is_none());
        assert_ne!(retry.attempt.unwrap().attempt_id, root.attempt_id);
        assert_eq!(
            game.auto_pay_mana(p, retry.revision, root.attempt_id, &Default::default()),
            Err(Error::StaleRevision)
        );
        verified_payment(&mut game, &Default::default());
    }
}

#[test]
fn a_tap_mana_ability_can_add_any_color_and_cause_simultaneous_life_loss() {
    use rustmage_core::cards::{
        ActivatedAbility, AmountValue, Card, Effect, Instruction, ManaProduction, PlayerSet,
        authored::CardRules, fixture_rules,
    };
    const MANA: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility::tap(&[
            Instruction::AddMana(ManaProduction::any_color(1)),
            Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(1)),
        ])],
        ..CardRules::EMPTY
    };
    let artifact = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &MANA)]);
    let player = Player::P0;
    let mut game = window(player);
    let source = spawn(&mut game, player, artifact, Zone::Battlefield);
    let blue = [0, 1, 0, 0, 0, 0];
    let action = game
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(
                action,
                Action::AnnounceMana { card, ability: 0, production, .. }
                    | Action::ActivateMana { card, ability: 0, production, .. }
                    if *card == source && *production == blue
            )
        })
        .expect("offered blue mana activation");
    let life = game.state.players.each_ref().map(|p| p.life);
    let view = game.observe(player);
    let index = view.actions.iter().position(|a| *a == action).unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, view.revision, index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    for branch in [&mut game, &mut indexed] {
        if branch.state.announcing.is_some() {
            pay(branch);
        }
        assert_eq!(branch.state.players[player.index()].mana, blue);
        assert_eq!(
            branch.state.players.each_ref().map(|p| p.life),
            life.map(|n| n - 1)
        );
        assert!(branch.object_view(source).tapped);
        assert!(branch.state.stack.is_empty());
    }
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn counter_scaled_color_choices_use_each_sources_own_count_before_sacrifice() {
    use rustmage::CounterKind;
    for (name, kind, count, slot, leaves) in [
        ("The Eternity Elevator", CounterKind::Charge, 20, 2, false),
        ("Glittering Stockpile", CounterKind::Stash, 2, 1, true),
    ] {
        let p = Player::P1;
        let mut game = window(p);
        if kind == CounterKind::Charge {
            put(&mut game, p, "Mirror Box", Zone::Battlefield);
        }
        let empty = put(&mut game, p, name, Zone::Battlefield);
        let source = put(&mut game, p, name, Zone::Battlefield);
        if kind == CounterKind::Charge {
            game.add_counter(empty, kind, count - 1);
        }
        game.add_counter(source, kind, count);
        announce_spell(&mut game, p, "Merfolk Trickster");
        let (_, revision, attempt) = request(&game);
        let before = game.snapshot();
        let reserved = AutoTapOptions {
            protected_sources: vec![game.object_ref(source)],
            ..AutoTapOptions::default()
        };
        let blocked = game.auto_pay_mana(p, revision, attempt, &reserved).unwrap();
        assert!(blocked.actions.is_empty());
        assert_eq!(game.snapshot(), before);
        let plan = verified_payment(&mut game, &AutoTapOptions::default());
        assert!(
            plan.actions
                .iter()
                .any(|a| matches!(a, Action::ActivateMana {
            card, ability, production, ..
        } if *card == source && *ability == slot && *production == [0,count as u32,0,0,0,0]))
        );
        assert!(!game.object_view(empty).tapped);
        assert_eq!(game.object_view(source).zone == Zone::Graveyard, leaves);
        assert_eq!(
            game.state.players[p.index()].mana,
            [0, count as u32 - 2, 0, 0, 0, 0]
        );
    }
}
