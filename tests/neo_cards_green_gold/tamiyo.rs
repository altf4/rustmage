use crate::support::*;
use rustmage_core::{cards::*, engine::*};
fn copies(game: &Game, name: &str) -> Vec<CardId> {
    (0..game.state.objects.len() as CardId)
        .filter(|&id| {
            let view = game.object_view(id);
            view.zone == Zone::Battlefield && view.is_token() && view.name() == name
        })
        .collect()
}

#[test]
fn exact_loyalty_only_offers_payable_target_values_and_copies_the_printed_permanent() {
    let walker = Card::from_name("Tamiyo, Compleated Sage").unwrap();
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, walker, Zone::Battlefield);
        game.set_counters(source, Counters::of(CounterKind::Loyalty, 5));
        let begin = Action::AnnounceActivate {
            card: source,
            ability: 1,
            counter_payment: Counters::default(),
        };
        let enemy = put(
            &mut game,
            player.other(),
            "Swiftfoot Boots",
            Zone::Graveyard,
        );
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        let instant = put(&mut game, player, "Shock", Zone::Graveyard);
        let expensive = put(&mut game, player, "Shivan Dragon", Zone::Graveyard);
        reject(&mut game, begin.clone());
        let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Graveyard);
        put(&mut game, player, "Hill Giant", Zone::Graveyard);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let mut zero = game.clone();
        put(&mut zero, player, "Mox Jasper", Zone::Graveyard);
        act(&mut zero, begin.clone());
        assert!(zero.source_counter_choice().unwrap().contains(0));
        let mut battle = game.clone();
        let siege = put(
            &mut battle,
            player,
            "Invasion of Zendikar // Awakened Skyclave",
            Zone::Graveyard,
        );
        act(&mut battle, begin.clone());
        act(&mut battle, Action::ChooseSourceCounterAmount { amount: 4 });
        act(
            &mut battle,
            Action::ChooseTarget {
                target: Target::Card(siege),
            },
        );
        let mut sparse = game.clone();
        sparse.add_counter(source, CounterKind::Loyalty, 1_000_000_000);
        act(&mut sparse, begin.clone());
        assert_eq!(
            sparse.source_counter_choice().unwrap().values,
            Some(vec![2, 4, 6])
        );

        act(&mut game, begin);
        let domain = game.source_counter_choice().unwrap();
        assert_eq!(domain.values, Some(vec![2, 4]));
        for amount in [0, 1, 3, 5, 6] {
            reject(&mut game, Action::ChooseSourceCounterAmount { amount });
        }
        let saved = game.snapshot();
        let select = Action::ChooseSourceCounterAmount { amount: 2 };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &select)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, select);
        assert_eq!(indexed.snapshot(), game.snapshot());
        for wrong in [enemy, land, instant, expensive] {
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
                target: Target::Card(boots),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::Loyalty), 3);
        let mut stale = game.clone();
        stale.move_object(boots, Zone::Exile);
        stale.move_object(boots, Zone::Graveyard);
        settle(&mut stale);
        assert!(copies(&stale, "Swiftfoot Boots").is_empty());
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(matches!(game.state.pending, Pending::EntryTimestamp { .. }));
        while matches!(game.state.pending, Pending::EntryTimestamp { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseEntryTimestamp { .. })
            });
        }
        settle(&mut game);
        assert_eq!(game.object_view(boots).zone, Zone::Exile);
        let created = copies(&game, "Swiftfoot Boots");
        assert_eq!(created.len(), 2);
        for &token in &created {
            assert!(game.has_subtype(token, "Equipment"));
            assert!(!game.has_subtype(token, "Nightmare"));
            assert_eq!(game.current_kinds(token), 16);
            assert_eq!(game.object_view(token).controller, player);
        }
        game.state.step = Step::Main2;
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.step, Step::End);
        settle(&mut game);
        assert_eq!(copies(&game, "Swiftfoot Boots"), created);

        game.restore(&saved).unwrap();
        assert_eq!(
            game.source_counter_choice().unwrap().values,
            Some(vec![2, 4])
        );
        assert_eq!(game.counter_count(source, CounterKind::Loyalty), 5);
        assert_eq!(game.object_view(boots).zone, Zone::Graveyard);
    }
}

fn cast_compleated(game: &mut Game, p: Player, name: &str, life: u32) -> CardId {
    let source = put(game, p, name, Zone::Hand);
    act(game, Action::AnnounceCast { card: source });
    let route = game
        .observe(p)
        .cost_choices
        .into_iter()
        .find(|route| route.phyrexian_life.unwrap_or(0) == life)
        .unwrap();
    act(game, Action::ChooseSpellCost { cost: route.index });
    if life != 0 {
        act(game, Action::BeginOrderedCosts);
        for clause in [CastCostClause::Life(life), CastCostClause::Mana] {
            let index = game
                .observe(p)
                .cast_costs
                .unwrap()
                .clauses
                .iter()
                .position(|entry| entry.clause == clause && !entry.paid)
                .unwrap() as u16;
            act(game, Action::ChooseCastCost { clause: index });
        }
    }
    pay(game);
    settle(game);
    source
}

#[test]
fn compleated_cost_and_the_legendary_book_use_the_real_sage() {
    let p = Player::P0;
    for life in [0, 2] {
        let mut g = scenario(p);
        let source = cast_compleated(&mut g, p, "Tamiyo, Compleated Sage", life);
        assert_eq!(g.state.players[p.index()].life, 20 - i128::from(life));
        assert_eq!(
            g.counter_count(source, CounterKind::Loyalty),
            5 - u64::from(life)
        );
        let checkpoint = g.snapshot();
        let artifact = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
        act(
            &mut g,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(artifact),
            },
        );
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        settle(&mut g);
        assert!(g.object_view(artifact).tapped);
        g.restore(&checkpoint).unwrap();
        g.set_counters(source, Counters::of(CounterKind::Loyalty, 7));
        act(
            &mut g,
            Action::AnnounceActivate {
                card: source,
                ability: 2,
                counter_payment: Counters::default(),
            },
        );
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        settle(&mut g);
        let books: Vec<_> = g
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                o.card == Card(7506) && o.zone == Zone::Battlefield && o.controller == p
            })
            .collect();
        assert_eq!(books.len(), 1);
        let book = g.object_view(books[0].0 as CardId);
        assert!(book.is_token() && book.has_subtype("Book"));
        assert_eq!(book.kinds & 16, 16);
        assert_eq!(book.colors, 0);
    }
}
