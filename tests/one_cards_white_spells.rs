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

fn activation(card: CardId, ability: u16, oil: u64) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::of(CounterKind::Oil, oil),
    }
}

#[test]
fn against_all_odds_blinks_under_owner_and_returns_the_second_target() {
    let player = Player::P0;
    let mut game = scenario(player);
    let stolen = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.record_control(game.object_ref(stolen), player, None);
    let old = game.object_ref(stolen);
    let grave = put(&mut game, player, "Swiftfoot Boots", Zone::Graveyard);
    let spell = put(&mut game, player, "Against All Odds", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(stolen),
        },
    );
    target(&mut game, grave);
    pay(&mut game);
    settle(&mut game);
    assert_ne!(game.object_ref(stolen), old);
    assert_eq!(game.object_view(stolen).controller, player.other());
    assert_eq!(game.object_view(grave).zone, Zone::Battlefield);
}

#[test]
fn corruption_updates_apostle_and_zealot_without_changing_intrinsic_stats() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let apostle = put(&mut game, player, "Apostle of Invasion", Zone::Hand);
    let aura = put(&mut game, player, "Zealot's Conviction", Zone::Hand);
    cast(&mut game, apostle, None);
    settle(&mut game);
    game.state.active = opponent;
    game.state.priority = player;
    cast(&mut game, aura, Some(Target::Card(apostle)));
    settle(&mut game);
    assert_eq!(stats(&game, apostle), (5, 5));
    assert!(
        !game
            .keywords(apostle)
            .intersects(Keywords::FIRST_STRIKE.union(Keywords::DOUBLE_STRIKE))
    );
    game.state.players[opponent.index()].poison_counters = 3;
    assert_eq!(stats(&game, apostle), (6, 5));
    assert!(
        game.keywords(apostle)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::DOUBLE_STRIKE))
    );
    game.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&game, apostle), (4, 4));
    assert!(!game.keywords(apostle).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn ambassador_and_wellspring_use_exact_oil_costs() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ambassador = put(&mut game, player, "Bladed Ambassador", Zone::Hand);
    let spring = put(&mut game, player, "Norn's Wellspring", Zone::Hand);
    for card in [ambassador, spring] {
        cast(&mut game, card, None);
        settle(&mut game);
    }
    assert_eq!(game.counter_count(ambassador, CounterKind::Oil), 1);
    act(&mut game, activation(ambassador, 0, 1));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(ambassador, CounterKind::Oil), 0);
    assert!(game.keywords(ambassador).contains(Keywords::INDESTRUCTIBLE));
    for _ in 0..2 {
        let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.move_object(bear, Zone::Graveyard);
        game.prepare_triggers();
        passes(&mut game);
        choose(&mut game, |action| {
            matches!(
                action,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Top,
                    ..
                }
            )
        });
    }
    assert_eq!(game.counter_count(spring, CounterKind::Oil), 2);
    act(&mut game, activation(spring, 0, 2));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(spring, CounterKind::Oil), 0);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert!(game.object_view(spring).tapped);
}

#[test]
fn leonin_tracks_attachment_and_wards_an_opposing_spell() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let leonin = put(&mut game, player, "Leonin Lightbringer", Zone::Hand);
    let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    cast(&mut game, leonin, None);
    settle(&mut game);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    game.state.priority = opponent;
    cast(&mut game, shock, Some(Target::Card(leonin)));
    passes(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.object_view(leonin).damage, 0);
    game.state.priority = player;
    act(&mut game, activation(boots, 0, 0));
    target(&mut game, leonin);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, leonin), (4, 3));
}

#[test]
fn artifact_entries_drive_mandible_veil_orthodoxy_and_affinity() {
    let player = Player::P0;
    let mut game = scenario(player);
    let mandible = put(&mut game, player, "Mandible Justiciar", Zone::Battlefield);
    let enforcer = put(&mut game, player, "Orthodoxy Enforcer", Zone::Battlefield);
    let veil = put(&mut game, player, "Veil of Assimilation", Zone::Hand);
    assert_eq!(stats(&game, enforcer), (2, 4));
    cast(&mut game, veil, None);
    passes(&mut game);
    // The two mandatory entry effects may require an explicit ordering choice.
    loop {
        match game.state.pending {
            Pending::OrderTriggers { .. } => {
                choose(&mut game, |action| {
                    matches!(action, Action::PutTrigger { .. })
                });
            }
            Pending::Targets { .. } => target(&mut game, mandible),
            _ => break,
        }
    }
    settle(&mut game);
    assert_eq!(stats(&game, mandible), (4, 3));
    assert!(
        game.keywords(mandible)
            .contains(Keywords::VIGILANCE.union(Keywords::LIFELINK))
    );
    assert_eq!(stats(&game, enforcer), (4, 4));

    let lookout = put(&mut game, player, "Swooping Lookout", Zone::Battlefield);
    assert!(
        game.keywords(lookout)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    let onslaught = put(&mut game, player, "Plated Onslaught", Zone::Hand);
    game.state.players[player.index()].mana = [2, 0, 0, 0, 0, 0];
    cast(&mut game, onslaught, None);
    settle(&mut game);
    assert_eq!(stats(&game, enforcer), (6, 5));
}

#[test]
fn planar_disruption_prohibits_abilities_and_vanishes_as_a_noncreature_target() {
    let player = Player::P0;
    let mut game = scenario(player);
    let prism = put(&mut game, player, "Prophetic Prism", Zone::Battlefield);
    let bear = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let aura = put(&mut game, player, "Planar Disruption", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(prism)));
    settle(&mut game);
    assert!(
        !game
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::ActivateMana { card, .. } if *card == prism))
    );

    let vanish = put(&mut game, player, "Vanish into Eternity", Zone::Hand);
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 2];
    act(&mut game, Action::AnnounceCast { card: vanish });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    target(&mut game, prism);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(prism).zone, Zone::Exile);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn porcelain_and_devotion_qualify_toxic_and_dancer_qualifies_poison() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let zealot = put(&mut game, player, "Porcelain Zealot", Zone::Battlefield);
    let chorus = put(&mut game, player, "Crawling Chorus", Zone::Battlefield);
    let dancer = put(&mut game, player, "Sinew Dancer", Zone::Battlefield);
    let devotion = put(&mut game, player, "Compleat Devotion", Zone::Hand);
    cast(&mut game, devotion, Some(Target::Card(chorus)));
    settle(&mut game);
    assert_eq!(stats(&game, chorus), (3, 3));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    target(&mut game, chorus);
    settle(&mut game);
    assert_eq!(stats(&game, chorus), (5, 5));
    reject(&mut game, activation(dancer, 1, 0));

    let mut uncorrupted = game.clone();
    uncorrupted.state.players[player.index()].mana = [1, 0, 0, 0, 0, 2];
    reject(&mut uncorrupted, activation(dancer, 0, 0));
    uncorrupted.state.players[player.index()].mana = [1, 0, 0, 0, 0, 3];
    act(&mut uncorrupted, activation(dancer, 0, 0));
    target(&mut uncorrupted, zealot);
    pay(&mut uncorrupted);
    assert!(uncorrupted.object_view(dancer).tapped);
    assert!(!uncorrupted.object_view(zealot).tapped);
    assert_eq!(uncorrupted.state.players[player.index()].mana, [0; 6]);
    settle(&mut uncorrupted);
    assert!(uncorrupted.object_view(zealot).tapped);

    game.state.players[opponent.index()].poison_counters = 3;
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 0];
    act(&mut game, activation(dancer, 1, 0));
    target(&mut game, zealot);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(zealot).tapped);
}
