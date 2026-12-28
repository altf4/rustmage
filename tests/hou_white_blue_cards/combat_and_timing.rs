use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn order_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

fn begin_combat(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(game);
}

fn end_step(game: &mut Game) {
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    order_triggers(game);
    settle(game);
}

#[test]
fn heroism_untaps_and_allows_a_second_distinct_block() {
    let mut game = scenario(P);
    let trick = put(&mut game, P.other(), "Act of Heroism", Zone::Hand);
    let blocker = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let attackers = [0; 3].map(|_| put(&mut game, P, "Grizzly Bears", Zone::Battlefield));
    game.state.objects[blocker as usize].tapped = true;
    begin_combat(&mut game);
    for card in attackers {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    game.state.players[P.other().index()].mana = [1, 0, 0, 0, 0, 1];
    cast(&mut game, trick, Some(Target::Card(blocker)));
    settle(&mut game);
    assert!(!game.object_view(blocker).tapped);
    assert_eq!(stats(&game, blocker), (4, 4));
    pass_pair(&mut game);
    for attacker in [attackers[0], attackers[1]] {
        let action = Action::Block { blocker, attacker };
        act(&mut game, action.clone());
        reject(&mut game, action);
    }
    reject(
        &mut game,
        Action::Block {
            blocker,
            attacker: attackers[2],
        },
    );
}

#[test]
fn angel_of_condemnation_uses_independent_timed_and_source_linked_exiles() {
    let mut game = scenario(P);
    let angel = put(&mut game, P, "Angel of Condemnation", Zone::Battlefield);
    let target_card = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(
        game.keywords(angel)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    for slot in [0, 1] {
        let mut branch = game.clone();
        act(&mut branch, activation(angel, slot));
        reject(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(angel),
            },
        );
        target(&mut branch, target_card);
        pay(&mut branch);
        settle(&mut branch);
        assert!(branch.object_view(angel).tapped);
        assert_eq!(branch.object_view(target_card).zone, Zone::Exile);
        end_step(&mut branch);
        if slot == 0 {
            assert_eq!(branch.object_view(target_card).zone, Zone::Battlefield);
        } else {
            assert_eq!(branch.object_view(target_card).zone, Zone::Exile);
            branch.move_object(angel, Zone::Graveyard);
            settle(&mut branch);
            assert_eq!(branch.object_view(target_card).zone, Zone::Battlefield);
            assert_eq!(branch.object_view(target_card).controller, P.other());
        }
    }
}

#[test]
fn angel_and_imaginary_threats_cycle_at_the_printed_generic_rate() {
    for name in ["Angel of the God-Pharaoh", "Imaginary Threats"] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut game, activation(card, 0));
        game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
        act(&mut game, activation(card, 0));
        pay(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    }
    let mut game = scenario(P);
    let angel = put(&mut game, P, "Angel of the God-Pharaoh", Zone::Hand);
    cast(&mut game, angel, None);
    settle(&mut game);
    assert_eq!(stats(&game, angel), (4, 4));
    assert!(game.keywords(angel).contains(Keywords::FLYING));
}

#[test]
fn desert_cards_qualify_by_its_controller_or_graveyard() {
    let mut game = scenario(P);
    let camel = put(&mut game, P, "Solitary Camel", Zone::Hand);
    let hold = put(&mut game, P, "Desert's Hold", Zone::Hand);
    let thirst = put(&mut game, P, "Unquenchable Thirst", Zone::Hand);
    let desert = put(&mut game, P, "Desert of the Mindful", Zone::Hand);
    let ordinary = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let mana_creature = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    put(
        &mut game,
        P.other(),
        "Desert of the Mindful",
        Zone::Graveyard,
    );
    cast(&mut game, camel, None);
    settle(&mut game);
    assert!(!game.keywords(camel).contains(Keywords::LIFELINK));
    game.move_object(desert, Zone::Graveyard);
    assert!(game.keywords(camel).contains(Keywords::LIFELINK));
    cast(&mut game, hold, Some(Target::Card(mana_creature)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 23);
    assert!(!game.legal_actions().iter().any(|action| matches!(action,
        Action::ActivateMana { card, .. } | Action::TapMana { card } if *card == mana_creature)));
    game.move_object(hold, Zone::Graveyard);
    assert!(game.legal_actions().iter().any(|action| matches!(action,
        Action::ActivateMana { card, .. } | Action::TapMana { card } if *card == mana_creature)));

    cast(&mut game, thirst, Some(Target::Card(ordinary)));
    pass_pair(&mut game);
    let mut dried = game.clone();
    dried.move_object(desert, Zone::Exile);
    settle(&mut dried);
    assert!(!dried.object_view(ordinary).tapped);
    assert!(!dried.keywords(camel).contains(Keywords::LIFELINK));
    settle(&mut game);
    assert!(game.object_view(ordinary).tapped);
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(game.state.active, P.other());
    assert!(game.object_view(ordinary).tapped);
}

#[test]
fn both_afflict_creatures_trigger_once_and_unblocked_eternal_draws() {
    for name in ["Eternal of Harsh Truths", "Spellweaver Eternal"] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Battlefield);
        if name == "Spellweaver Eternal" {
            let shock = put(&mut game, P, "Shock", Zone::Hand);
            cast(&mut game, shock, Some(Target::Player(P.other())));
            settle(&mut game);
            assert_eq!(stats(&game, source), (3, 2));
        }
        let before = game.state.players[P.other().index()].life;
        let blockers =
            [0; 2].map(|_| put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield));
        begin_combat(&mut game);
        act(&mut game, Action::Attack { card: source });
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);
        if name == "Eternal of Harsh Truths" {
            let mut unblocked = game.clone();
            act(&mut unblocked, Action::FinishBlockers);
            settle(&mut unblocked);
            assert_eq!(unblocked.state.players[P.index()].cards_drawn_this_turn, 1);
            assert_eq!(unblocked.state.players[P.other().index()].life, before);
        }
        for blocker in blockers {
            act(
                &mut game,
                Action::Block {
                    blocker,
                    attacker: source,
                },
            );
        }
        act(&mut game, Action::FinishBlockers);
        settle(&mut game);
        assert_eq!(game.state.players[P.other().index()].life, before - 2);
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn threats_and_last_words_affect_the_correct_next_untap_step() {
    let mut game = scenario(P);
    let threats = put(&mut game, P, "Imaginary Threats", Zone::Hand);
    let kefnet = put(&mut game, P, "Kefnet's Last Word", Zone::Hand);
    let mercy = put(&mut game, P, "Oketra's Last Mercy", Zone::Hand);
    let ally = put(&mut game, P, "Island", Zone::Battlefield);
    let foreign_land = put(&mut game, P.other(), "Forest", Zone::Battlefield);
    let target_card = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let mut creature_branch = game.clone();
    creature_branch.state.active = P.other();
    creature_branch.state.priority = P;
    cast(
        &mut creature_branch,
        threats,
        Some(Target::Player(P.other())),
    );
    settle(&mut creature_branch);
    begin_combat(&mut creature_branch);
    reject(&mut creature_branch, Action::FinishAttackers);
    act(&mut creature_branch, Action::Attack { card: target_card });
    act(&mut creature_branch, Action::FinishAttackers);
    creature_branch.begin_step(Step::Cleanup);
    creature_branch.finish_cleanup();
    creature_branch.begin_step(Step::Cleanup);
    creature_branch.finish_cleanup();
    assert_eq!(creature_branch.state.active, P.other());
    assert!(creature_branch.object_view(target_card).tapped);

    act(&mut game, Action::AnnounceCast { card: kefnet });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign_land),
        },
    );
    target(&mut game, target_card);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(target_card).controller, P);
    game.state.players[P.index()].life = 3;
    cast(&mut game, mercy, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    let late = put(&mut game, P, "Island", Zone::Battlefield);
    for id in [ally, foreign_land, late] {
        game.state.objects[id as usize].tapped = true;
    }
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(game.state.active, P.other());
    assert!(!game.object_view(foreign_land).tapped);
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(game.state.active, P);
    for id in [ally, late] {
        assert!(game.object_view(id).tapped);
    }
}

#[test]
fn paid_attack_and_activation_exertions_use_actual_avenger_steward_and_vizier() {
    let mut game = scenario(P);
    let avenger = put(&mut game, P, "Oketra's Avenger", Zone::Battlefield);
    let steward = put(&mut game, P, "Steward of Solidarity", Zone::Battlefield);
    let vizier = put(&mut game, P, "Vizier of the True", Zone::Battlefield);
    let blocker = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    act(&mut game, activation(steward, 0));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(vizier),
        },
    );
    target(&mut game, other);
    settle(&mut game);
    assert!(game.object_view(steward).tapped && game.object_view(other).tapped);
    let warrior = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(stats(&game, warrior), (1, 1));
    assert!(game.object_view(warrior).has_subtype("Warrior"));
    assert!(game.keywords(warrior).contains(Keywords::VIGILANCE));
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: avenger });
    act(&mut game, Action::Attack { card: vizier });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..2 {
        act(&mut game, Action::ChooseAttackExert { exert: true });
    }
    loop {
        match game.state.pending {
            Pending::OrderTriggers { .. } => order_triggers(&mut game),
            Pending::Targets { .. } => target(&mut game, other),
            _ => break,
        }
    }
    settle(&mut game);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            attacker: avenger,
            blocker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.object_view(avenger).zone, Zone::Battlefield);
    assert_eq!(game.object_view(avenger).damage, 0);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn discard_and_cycling_trigger_survivor_and_sphinx_once_per_card() {
    let mut game = scenario(P);
    let survivor = put(&mut game, P, "Cunning Survivor", Zone::Battlefield);
    let sphinx = put(&mut game, P, "Ominous Sphinx", Zone::Battlefield);
    let opponent = put(&mut game, P.other(), "Shivan Dragon", Zone::Battlefield);
    let cycle = put(&mut game, P, "Angel of the God-Pharaoh", Zone::Hand);
    act(&mut game, activation(cycle, 0));
    pay(&mut game);
    order_triggers(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(survivor),
        },
    );
    target(&mut game, opponent);
    settle(&mut game);
    assert_eq!(stats(&game, survivor), (2, 3));
    assert_eq!(stats(&game, opponent), (3, 5));
    assert!(game.keywords(survivor).contains(Keywords::CANT_BE_BLOCKED));
    assert!(game.keywords(sphinx).contains(Keywords::FLYING));

    let lesson = put(&mut game, P, "Faithful Mending", Zone::Hand);
    cast(&mut game, lesson, None);
    pass_pair(&mut game);
    for _ in 0..2 {
        choose(&mut game, |action| matches!(action, Action::Discard { .. }));
    }
    order_triggers(&mut game);
    while matches!(game.state.pending, Pending::Targets { .. }) {
        target(&mut game, opponent);
    }
    settle(&mut game);
    assert_eq!(stats(&game, survivor), (4, 3));
    assert_eq!(stats(&game, opponent), (-1, 5));
}

#[test]
fn conditional_camel_lifelink_checks_only_each_exact_source_on_wide_boards() {
    for (camels, unrelated) in [(2, 8), (24, 8), (2, 80), (24, 80)] {
        let mut game = scenario(P);
        let splendor = put(&mut game, P, "Overwhelming Splendor", Zone::Hand);
        cast(&mut game, splendor, Some(Target::Player(P.other())));
        settle(&mut game);
        let desert = put(&mut game, P, "Desert of the Mindful", Zone::Graveyard);
        let eligible = (0..camels)
            .map(|_| put(&mut game, P, "Solitary Camel", Zone::Battlefield))
            .collect::<Vec<_>>();
        let forbidden = put(&mut game, P.other(), "Solitary Camel", Zone::Battlefield);
        put(
            &mut game,
            P.other(),
            "Desert of the Mindful",
            Zone::Graveyard,
        );
        for _ in 0..unrelated {
            put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
        }

        Game::take_source_conditional_keyword_rows();
        let observation = game.observe(P.other());
        let scanned = Game::take_source_conditional_keyword_rows();
        for id in eligible {
            let view = observation
                .objects
                .iter()
                .find(|view| view.id == id)
                .unwrap();
            assert!(view.keywords.contains(Keywords::LIFELINK));
        }
        assert!(!game.keywords(forbidden).contains(Keywords::LIFELINK));
        assert_eq!(
            scanned,
            camels + 1,
            "{camels} own Camels and {unrelated} unrelated creatures"
        );
        game.move_object(desert, Zone::Exile);
        assert!(game.observe(P.other()).objects.iter().all(|view| {
            view.card != Card::from_name("Solitary Camel").unwrap()
                || !view.keywords.contains(Keywords::LIFELINK)
        }));
    }
}
