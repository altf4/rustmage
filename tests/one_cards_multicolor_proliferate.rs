use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack(game: &mut Game, cards: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn one_multicolor_proliferate_necrogen_grants_deathtouch_and_adds_one_for_each_toxic_hit() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Necrogen Rotpriest", Zone::Battlefield);
    let ally = put(&mut game, p, "Branchblight Stalker", Zone::Battlefield);
    let plain = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let foe = put(
        &mut game,
        p.other(),
        "Branchblight Stalker",
        Zone::Battlefield,
    );
    assert_eq!(game.object_view(source).toxic, 2);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for wrong in [plain, foe] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(
        game.object_view(ally)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );

    attack(&mut game, &[source, ally, plain]);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    assert_eq!(
        game.observe(p).players[p.other().index()].poison_counters,
        4
    );
    for _ in 0..2 {
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
    }
    settle(&mut game);
    assert_eq!(
        game.observe(p).players[p.other().index()].poison_counters,
        6
    );
}

#[test]
fn one_multicolor_proliferate_singer_grows_only_other_toxic_attackers() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Slaughter Singer", Zone::Battlefield);
    let ally = put(&mut game, p, "Branchblight Stalker", Zone::Battlefield);
    let plain = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let nonattacking = put(&mut game, p, "Ichorspit Basilisk", Zone::Battlefield);
    assert_eq!(game.object_view(source).toxic, 2);
    attack(&mut game, &[source, ally, plain]);
    settle(&mut game);
    assert_eq!(stats(&game, source), (2, 2));
    assert_eq!(stats(&game, ally), (4, 2));
    assert_eq!(stats(&game, plain), (2, 2));
    assert_eq!(stats(&game, nonattacking), (1, 3));
}

#[test]
fn one_multicolor_proliferate_observer_only_offers_payoff_for_other_creature_entries() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Tainted Observer", Zone::Hand);
    let entrant = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    game.state.players[p.other().index()].poison_counters = 1;
    cast(&mut game, source, None);
    settle(&mut game);
    assert!(game.object_view(source).keywords.contains(Keywords::FLYING));
    assert_eq!(game.object_view(source).toxic, 1);
    cast(&mut game, entrant, None);
    passes(&mut game);
    passes(&mut game);
    let mut declines = game.clone();
    act(&mut declines, Action::DeclineResolutionMana);
    assert!(declines.observe(p).proliferate_choice.is_none());
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [2, 0, 0, 0, 0, 0],
        },
    );
    act(&mut game, Action::ProliferatePlayer { player: p.other() });
    act(&mut game, Action::FinishProliferate);
    settle(&mut game);
    assert_eq!(
        game.observe(p).players[p.other().index()].poison_counters,
        2
    );
}

#[test]
fn one_multicolor_proliferate_reprinted_ovika_cast_and_voidwing_exact_graveyard_trigger() {
    let p = Player::P0;
    let mut game = scenario(p);
    let ovika = put(&mut game, p, "Ovika, Enigma Goliath", Zone::Battlefield);
    let source = put(&mut game, p, "Voidwing Hybrid", Zone::Graveyard);
    let other = put(&mut game, p.other(), "Voidwing Hybrid", Zone::Graveyard);
    let already_live = put(&mut game, p, "Voidwing Hybrid", Zone::Battlefield);
    let roots = put(&mut game, p, "Thirsting Roots", Zone::Hand);
    assert_eq!(
        game.object_view(ovika).card.info().oracle_id,
        Some("b05a2b5f-1b5c-4f1b-8a6b-525c5c8b8ba1")
    );
    assert!(game.object_view(ovika).keywords.contains(Keywords::FLYING));
    assert!(
        game.object_view(already_live)
            .keywords
            .contains(Keywords::FLYING)
    );
    assert_eq!(game.object_view(already_live).toxic, 1);
    act(&mut game, Action::AnnounceCast { card: roots });
    act(&mut game, Action::ChooseMode { mode: 1 });
    pay(&mut game);
    passes(&mut game);
    assert_eq!(game.object_view(roots).zone, Zone::Stack);
    let tokens: Vec<_> = game
        .observe(p)
        .objects
        .into_iter()
        .filter(|o| o.is_token())
        .collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(
        (tokens[0].power, tokens[0].toughness, tokens[0].colors),
        (1, 1, 8)
    );
    assert!(tokens[0].has_subtype("Phyrexian") && tokens[0].has_subtype("Goblin"));
    assert!(tokens[0].keywords.contains(Keywords::HASTE));
    passes(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    act(&mut game, Action::FinishProliferate);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    assert_eq!(game.object_view(already_live).zone, Zone::Battlefield);
    game.finish_cleanup();
    assert!(
        !game
            .object_view(tokens[0].id)
            .keywords
            .contains(Keywords::HASTE)
    );
}
