//! Search behavior shared by two existing Foundations definitions.
use crate::{
    flows::{advance, attack},
    forks::branch,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

fn search_fixture() -> (Game, [CardId; 4]) {
    let mut game = scenario(P);
    let cards = ["Island", "Mountain", "Swamp", "Evolving Wilds"]
        .map(|name| put(&mut game, P, name, Library));
    (game, cards)
}

fn check_search(game: &mut Game, [a, b, extra, nonbasic]: [CardId; 4]) {
    advance(game, |g| {
        matches!(g.state.pending, Pending::EffectSearch { .. })
    });
    assert!(game.observe(P).search_choice.is_some());
    assert!(game.observe(Q).search_choice.is_none());
    let choose = |card| Action::ChooseSearch { card };
    reject(game, choose(nonbasic));
    let foreign = *game.state.players[1].library.last().unwrap();
    reject(game, choose(foreign));
    let initial = game.snapshot();
    let rng = game.state.rng;
    for count in 0..=2 {
        let mut trial = game.clone();
        for card in [a, b].into_iter().take(count) {
            branch(&mut trial, choose(card));
            reject(&mut trial, choose(card));
            assert!(trial.observe(Q).search_choice.is_none());
        }
        if count == 2 {
            reject(&mut trial, choose(extra));
        }
        branch(&mut trial, Action::FinishSearch);
        settle(&mut trial);
        assert_ne!(trial.state.rng, rng);
        assert_eq!(
            trial.library_card_count(P),
            game.library_card_count(P) - count
        );
        for (i, id) in [a, b, extra, nonbasic].into_iter().enumerate() {
            let object = trial.object_view(id);
            if i < count {
                assert_eq!(object.zone, Battlefield);
                assert!(object.tapped);
                assert_eq!(object.controller, P);
            } else {
                assert_eq!(object.zone, Library);
            }
        }
        assert_eq!(game.snapshot(), initial);
    }
}

#[test]
fn hart_pays_three_and_sacrifices_before_the_private_search() {
    let (mut game, cards) = search_fixture();
    let hart = put(&mut game, P, "Burnished Hart", Hand);
    game.state.players[0].mana = [0, 0, 0, 0, 0, 6];
    cast(&mut game, hart, None);
    settle(&mut game);
    assert_eq!(stats(&game, hart), (2, 2));
    assert_eq!(game.object_view(hart).kinds, ARTIFACT_KIND | CREATURE_KIND);
    let activation = Action::AnnounceActivate {
        card: hart,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let mut short = game.clone();
    short.state.players[0].mana[5] = 2;
    reject(&mut short, activation.clone());
    branch(&mut game, activation.clone());
    pay(&mut game);
    assert_eq!(game.state.players[0].mana, [0; 6]);
    assert_eq!(game.object_view(hart).zone, Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.observe(P).search_choice.is_none());
    reject(&mut game, activation);
    check_search(&mut game, cards);
}

fn enchanted_bear(game: &mut Game) -> (CardId, CardId) {
    let bearer = put(game, P, "Bear Cub", Battlefield);
    let aura = put(game, P, "Ordeal of Nylea", Hand);
    cast(game, aura, Some(Target::Card(bearer)));
    settle(game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(bearer))
    );
    (bearer, aura)
}

#[test]
fn ordeal_counts_the_new_counter_and_sacrifices_at_or_above_three() {
    let (mut root, cards) = search_fixture();
    let (bearer, aura) = enchanted_bear(&mut root);
    for counters in 1..=3 {
        let mut game = root.clone();
        game.add_counter(bearer, CounterKind::PlusOne, counters);
        attack(&mut game, bearer);
        assert_eq!(game.state.stack.len(), 1);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(
            game.counter_count(bearer, CounterKind::PlusOne),
            counters + 1
        );
        if counters == 1 {
            assert!(game.on_battlefield(aura));
            assert!(game.state.stack.is_empty());
        } else {
            assert_eq!(game.object_view(aura).zone, Graveyard);
            assert_eq!(game.state.stack.len(), 1);
            check_search(&mut game, cards);
        }
    }
}

#[test]
fn ordeal_searches_after_an_independent_sacrifice_but_not_destruction() {
    let (mut game, cards) = search_fixture();
    let (bearer, aura) = enchanted_bear(&mut game);
    let mut destroyed = game.clone();
    let spell = put(&mut destroyed, P, "Disenchant", Hand);
    cast(&mut destroyed, spell, Some(Target::Card(aura)));
    let rng = destroyed.state.rng;
    settle(&mut destroyed);
    assert_eq!(destroyed.object_view(aura).zone, Graveyard);
    assert_eq!(destroyed.state.rng, rng);

    let drawn = put(&mut game, P, "Bear Cub", Library);
    let source = put(&mut game, P, "God-Eternal Bontu", Hand);
    cast(&mut game, source, None);
    let sacrifice = Action::Sacrifice {
        object: game.object_ref(aura),
    };
    advance(&mut game, |g| g.legal_actions().contains(&sacrifice));
    branch(&mut game, sacrifice);
    act(&mut game, Action::FinishEffectChoice);
    assert_eq!(game.object_view(aura).zone, Graveyard);
    assert_eq!(game.counter_count(bearer, CounterKind::PlusOne), 0);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(game.object_view(drawn).zone, Hand);
    check_search(&mut game, cards);
}
