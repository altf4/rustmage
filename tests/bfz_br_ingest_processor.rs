//! Paid actions for BFZ's Ingest and black/red Processor cards.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn start_combat(game: &mut Game, attack: Action, block: Option<Action>) {
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(game);
    act(game, attack);
    act(game, Action::FinishAttackers);
    passes(game);
    if let Some(block) = block {
        act(game, block);
    }
    act(game, Action::FinishBlockers);
    passes(game);
    settle(game);
}

fn aim(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn process(game: &Game, id: CardId) -> Action {
    Action::ProcessExiledCard {
        object: game.object_ref(id),
    }
}

#[test]
fn ingest_is_a_paid_drone_combat_trigger_that_exiles_the_damaged_players_top_card() {
    for (p, name, power, price) in [
        (Player::P0, "Culling Drone", 2, [0, 0, 1, 0, 0, 1]),
        (Player::P1, "Dominator Drone", 3, [0, 0, 1, 0, 0, 2]),
        (Player::P0, "Sludge Crawler", 1, [0, 0, 1, 0, 0, 0]),
        (Player::P1, "Vile Aggregate", 1, [0, 0, 0, 1, 0, 2]),
    ] {
        let q = p.other();
        let mut root = scenario(p);
        let drone = put(&mut root, p, name, Zone::Hand);
        root.state.players[p.index()].mana = price;
        assert_eq!(root.object_view(drone).colors, 0, "{name}");
        cast(&mut root, drone, None);
        assert_eq!(root.object_view(drone).colors, 0, "{name}");
        assert_eq!(root.state.players[p.index()].mana, [0; 6]);
        settle(&mut root);
        assert_eq!(root.object_view(drone).colors, 0, "{name}");
        assert_eq!(stats(&root, drone).0, power, "{name}");
        root.state.objects[drone as usize].summoning_sick = false;
        let top = put(&mut root, q, "Island", Zone::Library);
        let other_top = put(&mut root, p, "Mountain", Zone::Library);
        let blocker = put(&mut root, q, "Aegis Turtle", Zone::Battlefield);
        let walker = put(&mut root, q, "Narset, Parter of Veils", Zone::Battlefield);
        root.add_counter(walker, CounterKind::Loyalty, 5);
        for (attack, block, hits_player) in [
            (Action::Attack { card: drone }, None, true),
            (
                Action::Attack { card: drone },
                Some(Action::Block {
                    attacker: drone,
                    blocker,
                }),
                false,
            ),
            (
                Action::AttackPlaneswalker {
                    card: drone,
                    defender: root.object_ref(walker),
                },
                None,
                false,
            ),
        ] {
            let mut game = root.clone();
            start_combat(&mut game, attack, block);
            assert_eq!(
                game.state.players[q.index()].life,
                if hits_player { 20 - power } else { 20 },
                "{name}"
            );
            assert_eq!(
                game.object_view(top).zone,
                if hits_player {
                    Zone::Exile
                } else {
                    Zone::Library
                },
                "{name}"
            );
            assert_eq!(game.object_view(other_top).zone, Zone::Library, "{name}");
            if hits_player {
                assert!(!game.exiled_face_down(game.object_ref(top)), "{name}");
                assert_eq!(game.state.players[q.index()].library.len(), 8, "{name}");
            }
        }
    }
}

#[test]
fn ingested_card_pays_processor_assault_before_an_opponent_can_counter_it() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let drone = put(&mut root, p, "Culling Drone", Zone::Battlefield);
    let assault = put(&mut root, p, "Processor Assault", Zone::Hand);
    let target = put(&mut root, q, "Colossal Dreadmaw", Zone::Battlefield);
    let own = put(&mut root, p, "Swamp", Zone::Exile);
    let ingested = put(&mut root, q, "Island", Zone::Library);
    let announce = Action::AnnounceCast { card: assault };
    reject(&mut root, announce.clone());

    start_combat(&mut root, Action::Attack { card: drone }, None);
    assert_eq!(root.object_view(ingested).zone, Zone::Exile);
    for _ in 0..8 {
        if root.state.step == Step::Main2 {
            break;
        }
        act(&mut root, Action::Pass);
    }
    assert_eq!(root.state.step, Step::Main2);
    root.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    act(&mut root, announce);
    act(&mut root, aim(target));
    pay(&mut root);
    choose(&mut root, |action| {
        matches!(action, Action::ChooseCastCost { .. })
    });
    assert_eq!(root.object_view(ingested).zone, Zone::Exile);
    reject(&mut root, Action::DeclineProcessing);
    let own_pick = process(&root, own);
    reject(&mut root, own_pick);
    let ingested_pick = process(&root, ingested);
    act(&mut root, ingested_pick);
    assert_eq!(root.object_view(ingested).zone, Zone::Graveyard);
    assert_eq!(root.object_view(own).zone, Zone::Exile);
    assert_eq!(root.object_view(assault).zone, Zone::Stack);
    assert_eq!(root.state.players[p.index()].mana, [0; 6]);

    let mut countered = root.clone();
    act(&mut countered, Action::Pass);
    let counter = put(&mut countered, q, "Negate", Zone::Hand);
    countered.state.players[q.index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut countered, counter, Some(Target::Spell(assault)));
    settle(&mut countered);
    assert_eq!(countered.object_view(ingested).zone, Zone::Graveyard);
    assert_eq!(countered.object_view(assault).zone, Zone::Graveyard);
    assert_eq!(countered.object_view(target).damage, 0);

    settle(&mut root);
    assert_eq!(root.object_view(target).zone, Zone::Battlefield);
    assert_eq!(root.object_view(target).damage, 5);
}

#[test]
fn wasteland_strangler_fixes_the_target_before_processing_and_cannot_pay_for_a_lost_target() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let strangler = put(&mut root, p, "Wasteland Strangler", Zone::Hand);
    let exiled = put(&mut root, q, "Island", Zone::Exile);
    let target = put(&mut root, q, "Hill Giant", Zone::Battlefield);
    let other = put(&mut root, q, "Bear Cub", Zone::Battlefield);
    cast(&mut root, strangler, None);
    passes(&mut root);
    assert!(root.on_battlefield(strangler));
    assert!(root.observe(p).processor_choice.is_none());
    act(&mut root, aim(target));
    assert_eq!(root.object_view(exiled).zone, Zone::Exile);

    let mut lost = root.clone();
    act(&mut lost, Action::Pass);
    let bounce = put(&mut lost, q, "Unsummon", Zone::Hand);
    cast(&mut lost, bounce, Some(Target::Card(target)));
    settle(&mut lost);
    assert_eq!(lost.object_view(exiled).zone, Zone::Exile);
    assert_eq!(lost.object_view(target).zone, Zone::Hand);

    passes(&mut root);
    let mut declined = root.clone();
    act(&mut declined, Action::DeclineProcessing);
    assert_eq!(declined.object_view(exiled).zone, Zone::Exile);
    assert_eq!(stats(&declined, target), (3, 3));
    let selection = process(&root, exiled);
    act(&mut root, selection);
    settle(&mut root);
    assert_eq!(root.object_view(exiled).zone, Zone::Graveyard);
    assert_eq!(root.object_view(target).zone, Zone::Graveyard);
    assert_eq!(stats(&root, other), (2, 2));
}

#[test]
fn mind_rakers_optional_payment_makes_the_opponent_choose_their_own_discard() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let raker = put(&mut root, p, "Mind Raker", Zone::Hand);
    let opposing = put(&mut root, q, "Island", Zone::Exile);
    let own_exile = put(&mut root, p, "Forest", Zone::Exile);
    let first = put(&mut root, q, "Mountain", Zone::Hand);
    let second = put(&mut root, q, "Swamp", Zone::Hand);
    let mine = put(&mut root, p, "Plains", Zone::Hand);
    cast(&mut root, raker, None);
    passes(&mut root);
    passes(&mut root);
    assert!(root.on_battlefield(raker));
    assert_eq!(root.actor(), Some(p));
    assert_eq!(
        root.observe(p).processor_choice.unwrap().cards,
        [root.object_ref(opposing)]
    );
    let mut declined = root.clone();
    act(&mut declined, Action::DeclineProcessing);
    settle(&mut declined);
    assert_eq!(declined.object_view(opposing).zone, Zone::Exile);
    assert_eq!(declined.hand_count(q), 2);

    let own_pick = process(&root, own_exile);
    reject(&mut root, own_pick);
    let opponent_pick = process(&root, opposing);
    act(&mut root, opponent_pick);
    assert_eq!(root.actor(), Some(q));
    reject(&mut root, Action::Discard { card: mine });
    act(&mut root, Action::Discard { card: second });
    settle(&mut root);
    assert_eq!(root.object_view(opposing).zone, Zone::Graveyard);
    assert_eq!(root.object_view(second).zone, Zone::Graveyard);
    assert_eq!(root.object_view(first).zone, Zone::Hand);
    assert_eq!(root.object_view(mine).zone, Zone::Hand);
}

#[test]
fn dominator_drone_checks_the_other_colorless_creature_both_times() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let drone = put(&mut root, p, "Dominator Drone", Zone::Hand);
    put(&mut root, p, "Manalith", Zone::Battlefield);
    put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut root, q, "Ornithopter", Zone::Battlefield);

    let mut no_other = root.clone();
    cast(&mut no_other, drone, None);
    settle(&mut no_other);
    assert_eq!(no_other.state.players[q.index()].life, 20);

    let colorless = put(&mut root, p, "Ornithopter", Zone::Battlefield);
    cast(&mut root, drone, None);
    passes(&mut root);
    assert!(root.on_battlefield(drone));
    let mut interrupted = root.clone();
    let bounce = put(&mut interrupted, p, "Unsummon", Zone::Hand);
    cast(&mut interrupted, bounce, Some(Target::Card(colorless)));
    settle(&mut interrupted);
    assert_eq!(interrupted.object_view(colorless).zone, Zone::Hand);
    assert_eq!(interrupted.state.players[q.index()].life, 20);

    settle(&mut root);
    assert_eq!(root.state.players[q.index()].life, 18);
    assert_eq!(root.state.players[q.index()].damage_received_this_turn, 0);
}

#[test]
fn grave_birthing_leaves_the_graveyard_choice_to_the_opponent_and_draws_even_when_empty() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let own = put(&mut root, p, "Forest", Zone::Graveyard);
    let drawn = put(&mut root, p, "Mountain", Zone::Library);
    let spell = put(&mut root, p, "Grave Birthing", Zone::Hand);

    let mut empty = root.clone();
    cast(&mut empty, spell, Some(Target::Player(q)));
    settle(&mut empty);

    let first = put(&mut root, q, "Swamp", Zone::Graveyard);
    let second = put(&mut root, q, "Island", Zone::Graveyard);
    cast(&mut root, spell, Some(Target::Player(q)));
    passes(&mut root);
    assert_eq!(root.actor(), Some(q));
    let wrong = root.object_ref(own);
    reject(&mut root, Action::Sacrifice { object: wrong });
    let picked = root.object_ref(second);
    act(&mut root, Action::Sacrifice { object: picked });
    settle(&mut root);
    assert_eq!(root.object_view(first).zone, Zone::Graveyard);
    assert_eq!(root.object_view(second).zone, Zone::Exile);

    for game in [&mut empty, &mut root] {
        assert_eq!(game.object_view(drawn).zone, Zone::Hand);
        assert_eq!(game.object_view(own).zone, Zone::Graveyard);
        let scions: Vec<_> = game.controlled_token_ids(p).collect();
        assert_eq!(scions.len(), 1);
        let scion = scions[0];
        assert!(game.has_subtype(scion, "Eldrazi") && game.has_subtype(scion, "Scion"));
        assert_eq!(game.object_view(scion).colors, 0);
        assert_eq!(stats(game, scion), (1, 1));
        game.state.players[p.index()].mana = [0; 6];
        choose(
            game,
            |action| matches!(action, Action::ActivateMana { card, .. } if *card == scion),
        );
        assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 0, 0, 1]);
        assert!(!game.on_battlefield(scion));
    }
}

#[test]
fn sludge_crawlers_paid_pumps_stack_and_expire() {
    let p = Player::P0;
    let mut game = scenario(p);
    let crawler = put(&mut game, p, "Sludge Crawler", Zone::Battlefield);
    let activation = Action::AnnounceActivate {
        card: crawler,
        ability: 0,
        counter_payment: Counters::default(),
    };
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    for expected in [(2, 2), (3, 3)] {
        act(&mut game, activation.clone());
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        settle(&mut game);
        assert_eq!(stats(&game, crawler), expected);
    }
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    reject(&mut game, activation);
    game.finish_cleanup();
    assert_eq!(stats(&game, crawler), (1, 1));
}

#[test]
fn vile_aggregate_counts_colorless_creatures_including_itself_only_when_colorless() {
    let p = Player::P1;
    let mut game = scenario(p);
    let vile = put(&mut game, p, "Vile Aggregate", Zone::Hand);
    put(&mut game, p, "Manalith", Zone::Battlefield);
    put(&mut game, p.other(), "Ornithopter", Zone::Battlefield);
    assert_eq!(stats(&game, vile), (0, 5));
    put(&mut game, p, "Ornithopter", Zone::Battlefield);
    assert_eq!(stats(&game, vile), (1, 5));
    cast(&mut game, vile, None);
    settle(&mut game);
    assert_eq!(stats(&game, vile), (2, 5));
    assert!(game.keywords(vile).contains(Keywords::TRAMPLE));

    let make_blue = put(&mut game, p, "Cerulean Wisps", Zone::Hand);
    cast(&mut game, make_blue, Some(Target::Card(vile)));
    settle(&mut game);
    assert_eq!(game.object_view(vile).colors, colors::BLUE);
    assert_eq!(stats(&game, vile), (1, 5));
}
