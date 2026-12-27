//! War of the Spark printing identities reuse their established typed rules.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn start_attacks(game: &mut Game, cards: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in cards {
        act(game, Action::Attack { card });
    }
}

#[test]
fn war_pridemate_grows_on_life_gain_and_defiant_strike_pumps_then_draws() {
    let p = Player::P0;
    let mut game = scenario(p);
    let pridemate = put(&mut game, p, "Ajani's Pridemate", Zone::Battlefield);
    let giant = put(&mut game, p, "Bulwark Giant", Zone::Hand);
    cast(&mut game, giant, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 25);
    assert_eq!(game.counter_count(pridemate, CounterKind::PlusOne), 1);
    let top = game.top_library_card(p).unwrap();
    let strike = put(&mut game, p, "Defiant Strike", Zone::Hand);
    cast(&mut game, strike, Some(Target::Card(pridemate)));
    settle(&mut game);
    assert_eq!(stats(&game, pridemate), (4, 3));
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}

#[test]
fn war_divine_arrow_deals_four_to_an_attacker_or_blocker() {
    let p = Player::P0;
    let mut game = scenario(p);
    let attacker = put(&mut game, p, "Crystacean", Zone::Battlefield);
    let blocker = put(&mut game, p.other(), "Crystacean", Zone::Battlefield);
    let idle = put(&mut game, p.other(), "Crystacean", Zone::Battlefield);
    let arrow = put(&mut game, p, "Divine Arrow", Zone::Hand);
    start_attacks(&mut game, &[attacker]);
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::Block { attacker, blocker });
    act(&mut game, Action::FinishBlockers);
    game.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceCast { card: arrow });
    reject(&mut game, target(idle));
    for card in [attacker, blocker] {
        let mut branch = game.clone();
        act(&mut branch, target(card));
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(card).damage, 4);
    }
}

#[test]
fn war_revelation_draws_x_and_the_threshold_shuffles_untaps_and_removes_hand_limit() {
    let p = Player::P0;
    for x in [2, 10] {
        let mut game = scenario(p);
        for _ in 0..5 {
            put(&mut game, p, "Island", Zone::Library);
        }
        let land = put(&mut game, p, "Island", Zone::Battlefield);
        let grave = put(&mut game, p, "Bear Cub", Zone::Graveyard);
        game.state.objects[land as usize].tapped = true;
        let finale = put(&mut game, p, "Finale of Revelation", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: finale });
        act(&mut game, Action::ChooseX { value: x });
        pay(&mut game);
        pass_pair(&mut game);
        if x == 10 {
            let object = game.object_ref(land);
            act(&mut game, Action::SelectLand { object });
            act(&mut game, Action::FinishLandSelection);
            assert_ne!(game.object_view(grave).zone, Zone::Graveyard);
            assert!(!game.object_view(land).tapped);
        } else {
            assert_eq!(game.object_view(grave).zone, Zone::Graveyard);
            assert!(game.object_view(land).tapped);
        }
        assert_eq!(
            game.state.players[p.index()].cards_drawn_this_turn,
            u64::from(x)
        );
        assert_eq!(game.object_view(finale).zone, Zone::Exile);
        assert_eq!(
            game.observe(p).players[p.index()].no_maximum_hand_size,
            x == 10
        );
    }
}

#[test]
fn war_pegasus_and_battalion_observe_the_same_completed_attack() {
    let p = Player::P0;
    let mut game = scenario(p);
    let pegasus = put(&mut game, p, "Trusted Pegasus", Zone::Battlefield);
    let battalion = put(&mut game, p, "Makeshift Battalion", Zone::Battlefield);
    let attacker = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    start_attacks(&mut game, &[pegasus, battalion]);
    let mut short = game.clone();
    act(&mut short, Action::FinishAttackers);
    act(&mut short, target(battalion));
    settle(&mut short);
    assert_eq!(short.counter_count(battalion, CounterKind::PlusOne), 0);

    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..12 {
        if game.legal_actions().contains(&target(attacker)) {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    for card in [pegasus, idle] {
        reject(&mut game, target(card));
    }
    act(&mut game, target(attacker));
    settle(&mut game);
    assert_eq!(game.counter_count(battalion, CounterKind::PlusOne), 1);
    assert!(game.keywords(attacker).contains(Keywords::FLYING));
}

#[test]
fn war_krovod_and_wall_resolve_with_printed_stats_and_wall_scries() {
    let p = Player::P1;
    let mut game = scenario(p);
    let krovod = put(&mut game, p, "Ironclad Krovod", Zone::Hand);
    cast(&mut game, krovod, None);
    settle(&mut game);
    assert_eq!(stats(&game, krovod), (2, 5));
    assert_eq!(game.keywords(krovod), Keywords::NONE);
    let wall = put(&mut game, p, "Wall of Runes", Zone::Hand);
    let old_top = game.top_library_card(p).unwrap();
    cast(&mut game, wall, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(stats(&game, wall), (0, 4));
    assert!(game.keywords(wall).contains(Keywords::DEFENDER));
    assert!(game.observe(p.other()).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: old_top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_ne!(game.top_library_card(p), Some(old_top));
}
