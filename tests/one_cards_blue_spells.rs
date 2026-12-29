use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn order_scry(game: &mut Game, player: Player) {
    while game.observe(player).library_choice.is_some() {
        choose(game, |action| {
            matches!(
                action,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Top,
                    ..
                }
            )
        });
    }
}

#[test]
fn prowler_casts_on_the_other_turn_and_experiment_samples_live_artifacts() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    game.state.priority = player;
    let prowler = put(&mut game, player, "Chrome Prowler", Zone::Hand);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    cast(&mut game, prowler, None);
    passes(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    target(&mut game, giant);
    settle(&mut game);
    assert!(game.object_view(giant).tapped);

    let mut game = scenario(player);
    let experiment = put(&mut game, player, "Escaped Experiment", Zone::Hand);
    let giant = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let rock = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    cast(&mut game, experiment, None);
    settle(&mut game);
    game.state.objects[experiment as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: experiment });
    act(&mut game, Action::FinishAttackers);
    target(&mut game, giant);
    let mut removed = game.clone();
    removed.move_object(rock, Zone::Exile);
    settle(&mut removed);
    assert_eq!(stats(&removed, giant), (2, 3));
    settle(&mut game);
    assert_eq!(stats(&game, giant), (1, 3));
}

#[test]
fn eye_and_watcher_use_actual_other_artifact_entry_and_death() {
    let player = Player::P0;
    let mut game = scenario(player);
    let eye = put(&mut game, player, "Eye of Malcator", Zone::Hand);
    cast(&mut game, eye, None);
    passes(&mut game);
    passes(&mut game);
    order_scry(&mut game, player);
    assert!(!game.object_view(eye).is_creature());
    let watcher = put(&mut game, player, "Malcator's Watcher", Zone::Hand);
    cast(&mut game, watcher, None);
    settle(&mut game);
    assert_eq!(stats(&game, eye), (4, 4));
    assert!(game.object_view(eye).has_subtype("Eye"));
    assert!(
        game.keywords(watcher)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    let mut exiled = game.clone();
    exiled.move_object(watcher, Zone::Exile);
    settle(&mut exiled);
    assert_eq!(
        exiled.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    game.move_object(watcher, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    game.finish_cleanup();
    assert!(!game.object_view(eye).is_creature());
}

#[test]
fn curator_fisher_and_transplant_use_exact_zones_and_owned_discard() {
    let player = Player::P0;
    let mut game = scenario(player);
    let opt = put(&mut game, player, "Opt", Zone::Graveyard);
    let opponent_opt = put(&mut game, player.other(), "Opt", Zone::Graveyard);
    let curator = put(&mut game, player, "Meldweb Curator", Zone::Hand);
    cast(&mut game, curator, None);
    passes(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opponent_opt),
        },
    );
    target(&mut game, opt);
    settle(&mut game);
    assert_eq!(
        game.state.players[player.index()].library.last(),
        Some(&opt)
    );

    let old = put(&mut game, player, "Island", Zone::Hand);
    let fisher = put(&mut game, player, "Quicksilver Fisher", Zone::Hand);
    cast(&mut game, fisher, None);
    passes(&mut game);
    passes(&mut game);
    assert_eq!(game.object_view(opt).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: old });
    assert_eq!(game.object_view(old).zone, Zone::Graveyard);
    assert!(game.keywords(fisher).contains(Keywords::FLYING));

    let theorist = put(&mut game, player, "Transplant Theorist", Zone::Hand);
    cast(&mut game, theorist, None);
    passes(&mut game);
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: false });
    let artifact = put(&mut game, player, "Swiftfoot Boots", Zone::Hand);
    cast(&mut game, artifact, None);
    passes(&mut game);
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::Discard { card: opt });
    act(
        &mut game,
        Action::AnnounceActivate {
            card: theorist,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    target(&mut game, opt);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.state.players[player.index()].library.first(),
        Some(&opt)
    );
}

#[test]
fn blue_counterspells_preserve_mana_bounds_and_poisoned_controller() {
    let player = Player::P0;
    let opponent = player.other();
    for counter_name in ["Minor Misstep", "Bring the Ending", "Reject Imperfection"] {
        let mut game = scenario(player);
        game.state.players[opponent.index()].poison_counters = 3;
        let spell = put(&mut game, opponent, "Shock", Zone::Hand);
        let counter = put(&mut game, player, counter_name, Zone::Hand);
        game.state.priority = opponent;
        cast(&mut game, spell, Some(Target::Player(player)));
        act(&mut game, Action::Pass);
        cast(&mut game, counter, Some(Target::Spell(spell)));
        passes(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        if counter_name == "Reject Imperfection" {
            act(&mut game, Action::ProliferatePlayer { player: opponent });
            act(&mut game, Action::FinishProliferate);
            assert_eq!(game.state.players[opponent.index()].poison_counters, 4);
        }
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 20);
    }
}

#[test]
fn anatomist_and_insight_proliferate_after_tap_and_draw() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let anatomist = put(&mut game, player, "Gitaxian Anatomist", Zone::Hand);
    game.state.players[opponent.index()].poison_counters = 1;
    cast(&mut game, anatomist, None);
    passes(&mut game);
    for spell in ["Twiddle", "Unsummon"] {
        let mut interrupted = game.clone();
        let response = put(&mut interrupted, player, spell, Zone::Hand);
        cast(&mut interrupted, response, Some(Target::Card(anatomist)));
        passes(&mut interrupted);
        if spell == "Twiddle" {
            act(&mut interrupted, Action::ChooseOptional { accept: true });
            assert!(interrupted.object_view(anatomist).tapped);
        }
        passes(&mut interrupted);
        assert_eq!(interrupted.state.pending, Pending::Priority);
        assert!(interrupted.state.stack.is_empty());
        assert_eq!(
            interrupted.state.players[opponent.index()].poison_counters,
            1
        );
    }
    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert!(!decline.object_view(anatomist).tapped);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.object_view(anatomist).tapped);
    act(&mut game, Action::ProliferatePlayer { player: opponent });
    act(&mut game, Action::FinishProliferate);
    let insight = put(&mut game, player, "Vivisurgeon's Insight", Zone::Hand);
    cast(&mut game, insight, None);
    passes(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
    act(&mut game, Action::ProliferatePlayer { player: opponent });
    act(&mut game, Action::FinishProliferate);
    assert_eq!(game.state.players[opponent.index()].poison_counters, 3);
}

#[test]
fn ascent_adds_toxic_and_logbook_discounts_other_artifacts() {
    let player = Player::P0;
    let mut game = scenario(player);
    let mite = put(&mut game, player, "Crawling Chorus", Zone::Battlefield);
    let ascent = put(&mut game, player, "Aspirant's Ascent", Zone::Hand);
    cast(&mut game, ascent, Some(Target::Card(mite)));
    settle(&mut game);
    assert_eq!(stats(&game, mite), (2, 4));
    assert_eq!(game.object_view(mite).toxic, 2);
    assert!(game.keywords(mite).contains(Keywords::FLYING));

    let logbook = put(&mut game, player, "Tamiyo's Logbook", Zone::Hand);
    cast(&mut game, logbook, None);
    settle(&mut game);
    for _ in 0..4 {
        put(&mut game, player, "Candy Trail", Zone::Battlefield);
    }
    let mut blue_only = game.clone();
    blue_only.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    let announce = Action::AnnounceActivate {
        card: logbook,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut blue_only, announce.clone());
    put(&mut blue_only, player, "Candy Trail", Zone::Battlefield);
    act(&mut blue_only, announce);
    pay(&mut blue_only);
    settle(&mut blue_only);
    assert!(blue_only.object_view(logbook).tapped);
    assert_eq!(
        blue_only.state.players[player.index()].cards_drawn_this_turn,
        1
    );
}
