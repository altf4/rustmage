//! Green card rules, land play allowances, and actual landfall outcomes.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn choose_object(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

fn kick(game: &mut Game, card: CardId, pay_kicker: bool, targets: &[CardId]) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseKicker { pay: pay_kicker });
    for &card in targets {
        act(game, target(card));
    }
    pay(game);
}

fn finish_search(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(game, Action::FinishSearch);
    }
}

fn insects(game: &Game, p: Player) -> Vec<ObjectView> {
    game.observe(p)
        .objects
        .into_iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == p
                && o.is_token()
                && o.has_subtype("Insect")
        })
        .collect()
}

#[test]
fn adventure_awaits_chooses_a_creature_or_draws_the_card_below_the_window() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Adventure Awaits", Zone::Hand);
    let sixth = put(&mut game, p, "Opt", Zone::Library);
    let mut miss = 0;
    for _ in 0..4 {
        miss = put(&mut game, p, "Forest", Zone::Library);
    }
    let creature = put(&mut game, p, "Bear Cub", Zone::Library);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    reject(&mut game, Action::SelectLibrary { card: miss });
    reject(&mut game, Action::SelectLibrary { card: sixth });

    let mut none = game.clone();
    act(&mut none, Action::FinishLibrarySelection);
    assert_eq!(none.object_view(sixth).zone, Zone::Hand);
    assert_eq!(none.object_view(creature).zone, Zone::Library);

    act(&mut game, Action::SelectLibrary { card: creature });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(game.object_view(sixth).zone, Zone::Library);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);
}

#[test]
fn ancient_greenwarden_enables_graveyard_lands_and_doubles_the_correct_triggers() {
    let p = Player::P0;
    let mut game = scenario(p);
    let warden = put(&mut game, p, "Ancient Greenwarden", Zone::Battlefield);
    let insect = put(&mut game, p, "Kazandu Nectarpot", Zone::Battlefield);
    let opposing = put(&mut game, p.other(), "Kazandu Nectarpot", Zone::Battlefield);
    let land = put(&mut game, p, "Forest", Zone::Graveyard);
    assert!(game.keywords(warden).contains(Keywords::REACH));
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(
        game.state
            .stack
            .iter()
            .chain(&game.state.ordering_triggers)
            .filter(|item| { item.source.is_some_and(|s| s.id == insect) })
            .count(),
        2
    );
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].life, STARTING_LIFE + 2);
    assert_eq!(
        game.observe(p).players[p.other().index()].life,
        STARTING_LIFE
    );
    assert!(game.on_battlefield(opposing));
}

#[test]
fn ashaya_has_live_land_stats_and_grants_forest_only_to_controlled_nontokens() {
    let p = Player::P1;
    let mut game = scenario(p);
    put(&mut game, p, "Island", Zone::Battlefield);
    let ashaya = put(&mut game, p, "Ashaya, Soul of the Wild", Zone::Battlefield);
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let drake = spawn(&mut game, p, Card::DrakeToken, Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, ashaya), (3, 3));
    assert_eq!(game.object_view(bear).kinds & 3, 3);
    assert!(game.has_subtype(bear, "Forest"));
    assert_eq!(game.object_view(drake).kinds & 2, 0);
    assert_eq!(game.object_view(enemy).kinds & 2, 0);
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, Action::TapMana { card: bear });
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 0, 1, 0]);
    game.move_object(ashaya, Zone::Graveyard);
    assert_eq!(stats(&game, ashaya), (1, 1));
    assert_eq!(game.object_view(bear).kinds & 2, 0);
}

#[test]
fn green_modal_lands_enter_tapped_as_the_chosen_faces_and_make_green() {
    let p = Player::P0;
    for (physical, land_name) in [
        (
            "Bala Ged Recovery // Bala Ged Sanctuary",
            "Bala Ged Sanctuary",
        ),
        ("Kazandu Mammoth // Kazandu Valley", "Kazandu Valley"),
        ("Khalni Ambush // Khalni Territory", "Khalni Territory"),
    ] {
        let mut game = scenario(p);
        let modal = put(&mut game, p, physical, Zone::Hand);
        act(&mut game, Action::PlayLandBack { card: modal });
        assert_eq!(game.object_view(modal).name, land_name);
        assert!(game.object_view(modal).tapped);
        assert_eq!(game.object_view(modal).kinds, 2);
        game.state.objects[modal as usize].tapped = false;
        game.state.players[p.index()].mana = [0; 6];
        act(
            &mut game,
            Action::ActivateMana {
                card: modal,
                ability: 0,
                payment: [0; 6],
                production: [0, 0, 0, 0, 1, 0],
                counter_payment: Counters::default(),
            },
        );
        assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 0, 1, 0]);
        game.move_object(modal, Zone::Graveyard);
        assert_eq!(
            game.object_view(modal).card,
            Card::from_name(physical).unwrap()
        );
    }
}

#[test]
fn bala_ged_recovery_returns_any_own_graveyard_card() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(
        &mut game,
        p,
        "Bala Ged Recovery // Bala Ged Sanctuary",
        Zone::Hand,
    );
    let own = put(&mut game, p, "Forest", Zone::Graveyard);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(enemy));
    act(&mut game, target(own));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
}

#[test]
fn canopy_baloth_and_kazandu_mammoth_receive_independent_landfall_bonuses() {
    let p = Player::P0;
    let mut game = scenario(p);
    let baloth = put(&mut game, p, "Canopy Baloth", Zone::Battlefield);
    let mammoth = put(
        &mut game,
        p,
        "Kazandu Mammoth // Kazandu Valley",
        Zone::Battlefield,
    );
    let land = put(&mut game, p, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut game);
    assert_eq!(stats(&game, baloth), (6, 5));
    assert_eq!(stats(&game, mammoth), (5, 5));
}

#[test]
fn cragplate_baloth_enters_with_paid_counters_and_cannot_be_countered() {
    let p = Player::P1;
    for paid in [false, true] {
        let mut game = scenario(p);
        let baloth = put(&mut game, p, "Cragplate Baloth", Zone::Hand);
        let counter = put(&mut game, p.other(), "Counterspell", Zone::Hand);
        kick(&mut game, baloth, paid, &[]);
        if game.actor() != Some(p.other()) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, counter, Some(Target::Spell(baloth)));
        settle(&mut game);
        assert!(game.on_battlefield(baloth));
        assert_eq!(
            game.counter_count(baloth, CounterKind::PlusOne),
            if paid { 4 } else { 0 }
        );
        assert!(
            game.keywords(baloth)
                .contains(Keywords::HEXPROOF.union(Keywords::HASTE))
        );
    }
}

#[test]
fn dauntless_survivor_and_hornbeetle_use_actual_counter_placements() {
    let p = Player::P0;
    let mut game = scenario(p);
    let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    for chosen in [own, enemy] {
        let survivor = put(&mut game, p, "Dauntless Survivor", Zone::Hand);
        cast(&mut game, survivor, None);
        pass_pair(&mut game);
        act(&mut game, target(chosen));
        settle(&mut game);
        assert_eq!(game.counter_count(chosen, CounterKind::PlusOne), 1);
    }
    game.move_object(own, Zone::Graveyard);
    put(&mut game, p, "Iridescent Hornbeetle", Zone::Battlefield);
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    let made = insects(&game, p);
    assert_eq!(made.len(), 1);
    assert_eq!((made[0].power, made[0].toughness), (1, 1));
}

#[test]
fn joraga_visionary_draws_and_murasa_brute_contributes_its_warrior_type() {
    let p = Player::P1;
    let mut game = scenario(p);
    let visionary = put(&mut game, p, "Joraga Visionary", Zone::Hand);
    let brute = put(&mut game, p, "Murasa Brute", Zone::Hand);
    cast(&mut game, visionary, None);
    settle(&mut game);
    assert_eq!(stats(&game, visionary), (3, 2));
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    cast(&mut game, brute, None);
    settle(&mut game);
    assert_eq!(stats(&game, brute), (3, 3));
    assert!(game.has_subtype(brute, "Warrior") && game.has_subtype(brute, "Troll"));
    assert_eq!(
        game.stat_value(StatValue::PartySize, game.object_ref(brute), p),
        2
    );
}

#[test]
fn kazandu_stomper_returns_up_to_two_lands_to_their_owners() {
    let p = Player::P0;
    let mut game = scenario(p);
    let stomper = put(&mut game, p, "Kazandu Stomper", Zone::Hand);
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    let borrowed = put(&mut game, p.other(), "Island", Zone::Battlefield);
    game.record_control(game.object_ref(borrowed), p, None);
    let foreign = put(&mut game, p.other(), "Island", Zone::Battlefield);
    cast(&mut game, stomper, None);
    pass_pair(&mut game);
    assert!(game.keywords(stomper).contains(Keywords::TRAMPLE));
    pass_pair(&mut game);

    let mut none = game.clone();
    act(&mut none, Action::FinishEffectChoice);
    assert!(none.on_battlefield(land));
    let invalid = choose_object(&game, foreign);
    reject(&mut game, invalid);
    for card in [land, borrowed] {
        let choice = choose_object(&game, card);
        act(&mut game, choice);
    }
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(borrowed).zone, Zone::Hand);
    assert_eq!(game.object_view(borrowed).owner, p.other());
}

#[test]
fn khalni_ambush_fights_only_with_both_targets_still_legal() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(
        &mut game,
        p,
        "Khalni Ambush // Khalni Territory",
        Zone::Hand,
    );
    let own = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(enemy));
    act(&mut game, target(own));
    reject(&mut game, target(own));
    act(&mut game, target(enemy));
    pay(&mut game);

    let mut illegal = game.clone();
    illegal.move_object(enemy, Zone::Exile);
    settle(&mut illegal);
    assert_eq!(illegal.object_view(own).damage, 0);
    settle(&mut game);
    assert_eq!(game.object_view(own).damage, 2);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
}

#[test]
fn lotus_cobra_resolves_on_the_stack_and_can_choose_any_color_but_colorless() {
    let p = Player::P0;
    let mut game = scenario(p);
    let cobra = put(&mut game, p, "Lotus Cobra", Zone::Battlefield);
    let land = put(&mut game, p, "Forest", Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    assert_eq!(game.state.stack.last().unwrap().source.unwrap().id, cobra);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseMana {
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    act(
        &mut game,
        Action::ChooseMana {
            production: [0, 0, 1, 0, 0, 0],
        },
    );
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 1, 0, 0, 0]);
}

#[test]
fn might_of_murasa_and_murasa_sproutling_use_their_paid_kicker_results() {
    let p = Player::P1;
    for paid in [false, true] {
        let mut game = scenario(p);
        let brute = put(&mut game, p, "Murasa Brute", Zone::Battlefield);
        let might = put(&mut game, p, "Might of Murasa", Zone::Hand);
        let sprout = put(&mut game, p, "Murasa Sproutling", Zone::Hand);
        let wrong = put(&mut game, p, "Opt", Zone::Graveyard);
        kick(&mut game, might, paid, &[brute]);
        settle(&mut game);
        let value = if paid { 8 } else { 6 };
        assert_eq!(stats(&game, brute), (value, value));
        kick(&mut game, sprout, paid, &[]);
        pass_pair(&mut game);
        if paid {
            reject(&mut game, target(wrong));
            act(&mut game, target(might));
            settle(&mut game);
        }
        assert_eq!(
            game.object_view(might).zone,
            if paid { Zone::Hand } else { Zone::Graveyard }
        );
    }
}

#[test]
fn nissas_zendikon_preserves_land_mana_and_follows_only_the_exact_graveyard_arrival() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Nissa's Zendikon", Zone::Hand);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(stats(&game, land), (4, 4));
    assert_eq!(game.object_view(land).kinds & 3, 3);
    assert!(game.has_subtype(land, "Elemental") && game.has_subtype(land, "Forest"));
    assert!(
        game.keywords(land)
            .contains(Keywords::REACH.union(Keywords::HASTE))
    );

    game.move_object(land, Zone::Graveyard);
    game.prepare_triggers();
    let mut changed = game.clone();
    changed.move_object(land, Zone::Exile);
    changed.move_object(land, Zone::Graveyard);
    settle(&mut changed);
    assert_eq!(changed.object_view(land).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(land).owner, p.other());
}

#[test]
fn oran_rief_ooze_places_counters_on_the_current_marked_attackers_only() {
    let p = Player::P1;
    let mut game = scenario(p);
    let ooze = put(&mut game, p, "Oran-Rief Ooze", Zone::Hand);
    let marked = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let unmarked = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, ooze, None);
    pass_pair(&mut game);
    reject(&mut game, target(foreign));
    act(&mut game, target(marked));
    settle(&mut game);
    game.state.objects[ooze as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [ooze, marked, unmarked] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    game.add_counter(ooze, CounterKind::PlusOne, 1);
    settle(&mut game);
    assert_eq!(game.counter_count(ooze, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(marked, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(unmarked, CounterKind::PlusOne), 0);
}

#[test]
fn reclaim_the_wastes_and_roiling_regrowth_search_for_only_basic_lands() {
    let p = Player::P0;
    for name in ["Reclaim the Wastes", "Roiling Regrowth"] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, name, Zone::Hand);
        let mountain = put(&mut game, p, "Mountain", Zone::Library);
        let island = put(&mut game, p, "Island", Zone::Library);
        let forge = put(&mut game, p, "Battlefield Forge", Zone::Library);
        let land = put(&mut game, p, "Forest", Zone::Battlefield);
        let regrowth = name == "Roiling Regrowth";
        if regrowth {
            cast(&mut game, spell, None);
        } else {
            kick(&mut game, spell, true, &[]);
        }
        assert!(game.on_battlefield(land));
        pass_pair(&mut game);
        if regrowth {
            let sacrifice = Action::Sacrifice {
                object: game.object_ref(land),
            };
            act(&mut game, sacrifice);
            assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        }
        reject(&mut game, Action::ChooseSearch { card: forge });
        for card in [mountain, island] {
            act(&mut game, Action::ChooseSearch { card });
        }
        finish_search(&mut game);
        for card in [mountain, island] {
            assert_eq!(
                game.object_view(card).zone,
                if regrowth {
                    Zone::Battlefield
                } else {
                    Zone::Hand
                }
            );
            if regrowth {
                assert!(game.object_view(card).tapped);
            }
        }
    }
}

#[test]
fn scale_the_heights_delivers_the_nontargeted_effects_with_zero_targets() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Scale the Heights", Zone::Hand);
    let creature = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut lost_target = game.clone();
    act(&mut lost_target, target(creature));
    pay(&mut lost_target);
    lost_target.move_object(creature, Zone::Graveyard);
    settle(&mut lost_target);
    assert_eq!(
        lost_target.state.players[p.index()].cards_drawn_this_turn,
        0
    );
    assert_eq!(
        lost_target.state.players[p.index()].extra_land_plays_remaining,
        0
    );

    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].life, STARTING_LIFE + 2);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    for _ in 0..2 {
        let land = put(&mut game, p, "Forest", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
    }
    let third = put(&mut game, p, "Forest", Zone::Hand);
    reject(&mut game, Action::PlayLand { card: third });
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 0);
}

#[test]
fn scute_swarm_copies_its_source_only_at_six_lands() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Scute Swarm", Zone::Battlefield);
    game.add_counter(source, CounterKind::PlusOne, 3);
    for _ in 0..4 {
        put(&mut game, p, "Forest", Zone::Battlefield);
    }
    let player = &mut game.state.players[p.index()];
    player.extra_land_plays_granted = 1;
    player.extra_land_plays_remaining = 1;
    for count in [1, 2] {
        let land = put(&mut game, p, "Forest", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        settle(&mut game);
        let made = insects(&game, p);
        assert_eq!(made.len(), count);
        assert_eq!(
            made.iter()
                .filter(|token| token.name == "Scute Swarm")
                .count(),
            count - 1
        );
        assert!(
            made.iter()
                .all(|token| token.power == 1 && token.toughness == 1)
        );
    }
}

#[test]
fn skyclave_pick_axe_attaches_on_entry_and_landfall_boosts_the_new_bearer() {
    let p = Player::P1;
    let mut game = scenario(p);
    let axe = put(&mut game, p, "Skyclave Pick-Axe", Zone::Hand);
    let first = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    cast(&mut game, axe, None);
    pass_pair(&mut game);
    act(&mut game, target(first));
    settle(&mut game);
    assert_eq!(
        game.object_view(axe).attached_to,
        Some(game.object_ref(first))
    );

    act(
        &mut game,
        Action::AnnounceActivate {
            card: axe,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, target(second));
    pay(&mut game);
    settle(&mut game);
    let land = put(&mut game, p, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    settle(&mut game);
    assert_eq!(stats(&game, first), (2, 2));
    assert_eq!(stats(&game, second), (5, 5));
}
