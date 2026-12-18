//! The Saga instruction follows the mill event and sees freshly milled cards.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn chapter(g: &mut Game, source: CardId, number: u64) {
    g.begin_step(Step::Main1);
    g.prepare_triggers();
    assert_eq!(g.counter_count(source, CounterKind::Lore), number);
}

fn exile(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    branch(g, Action::Sacrifice { object });
    settle(g);
    assert_eq!(g.object_view(id).zone, Zone::Exile);
}

fn zombies(g: &Game, p: Player, count: usize) {
    let ids: Vec<_> = g.controlled_token_ids(p).collect();
    assert_eq!(ids.len(), count);
    for id in ids {
        let v = g.object_view(id);
        assert!(v.has_subtype("Zombie") && !v.tapped);
        assert_eq!((v.colors, v.power, v.toughness), (4, 2, 2));
    }
}

#[test]
fn aphemia_offers_an_enchantment_only_on_its_controllers_end_step() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Aphemia, the Cacophony", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert!(g.keywords(source).contains(Keywords::FLYING));
    let own = put(&mut g, p, "Mire's Grasp", Zone::Graveyard);
    let creature = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Nyxborn Marauder", Zone::Graveyard);
    let mut away = g.clone();
    away.state.active = p.other();
    away.begin_step(Step::End);
    away.prepare_triggers();
    assert!(away.state.stack.is_empty());
    g.begin_step(Step::End);
    g.prepare_triggers();
    passes(&mut g);
    for id in [creature, other] {
        let object = g.object_ref(id);
        reject(&mut g, Action::Sacrifice { object });
    }
    let mut decline = g.clone();
    branch(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    zombies(&decline, p, 0);
    assert_eq!(decline.object_view(own).zone, Zone::Graveyard);
    exile(&mut g, own);
    zombies(&g, p, 1);
}

#[test]
fn tymaret_mills_three_twice_then_counts_your_zombies_for_both_life_and_scry() {
    let p = Player::P0;
    let mut g = scenario(p);
    let saga = put(&mut g, p, "Tymaret Calls the Dead", Zone::Hand);
    let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut g, p, "Grizzly Bears", Zone::Library);
    for _ in 0..2 {
        put(&mut g, p, "Plains", Zone::Library);
    }
    let first = put(&mut g, p, "Mire's Grasp", Zone::Library);
    let land = put(&mut g, p, "Forest", Zone::Library);
    put(&mut g, p, "Island", Zone::Library);
    cast(&mut g, saga, None);
    passes(&mut g);
    assert_eq!(g.counter_count(saga, CounterKind::Lore), 1);
    passes(&mut g);
    assert_eq!(g.state.players[p.index()].library.len(), 11);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    for id in [foreign, land] {
        let object = g.object_ref(id);
        reject(&mut g, Action::Sacrifice { object });
    }
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    zombies(&decline, p, 0);
    exile(&mut g, first);
    zombies(&g, p, 1);
    chapter(&mut g, saga, 2);
    passes(&mut g);
    assert_eq!(g.state.players[p.index()].library.len(), 8);
    exile(&mut g, second);
    zombies(&g, p, 2);
    put(&mut g, p, "Discordant Piper", Zone::Battlefield);
    put(&mut g, p.other(), "Discordant Piper", Zone::Battlefield);
    chapter(&mut g, saga, 3);
    passes(&mut g);
    assert_eq!(g.state.players[p.index()].life, 23);
    let look = g.observe(p).library_choice.unwrap();
    assert_eq!(look.remaining.len(), 3);
    assert!(!look.surveil);
    assert!(g.observe(p.other()).library_choice.is_none());
    for card in look.remaining {
        act(
            &mut g,
            Action::ArrangeLibrary {
                card: card.id,
                destination: LibraryDestination::Top,
            },
        );
    }
    settle(&mut g);
    assert_eq!(g.object_view(saga).zone, Zone::Graveyard);
}

#[test]
fn elspeths_nightmare_rechecks_power_then_reveals_discards_and_exiles() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Elspeth's Nightmare", Zone::Hand);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let grave = put(&mut g, p, "Island", Zone::Graveyard);
    let small = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let big = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let hand =
        ["Mountain", "Grizzly Bears", "Shock"].map(|name| put(&mut g, p.other(), name, Zone::Hand));
    cast(&mut g, source, None);
    passes(&mut g);
    for id in [big, own] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    aim(&mut g, Target::Card(small));
    let mut boosted = g.clone();
    boosted.add_counter(small, CounterKind::PlusOne, 1);
    settle(&mut boosted);
    assert_eq!(boosted.object_view(small).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(small).zone, Zone::Graveyard);
    chapter(&mut g, source, 2);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    aim(&mut g, Target::Player(p.other()));
    assert!(!g.observe(p).known_hand.contains(&g.object_ref(hand[2])));
    passes(&mut g);
    assert_eq!(g.actor(), Some(p));
    assert!(
        hand.iter()
            .all(|&id| g.observe(p).known_hand.contains(&g.object_ref(id)))
    );
    for id in &hand[..2] {
        let object = g.object_ref(*id);
        reject(&mut g, Action::ChooseRevealedDiscard { object });
    }
    let object = g.object_ref(hand[2]);
    branch(&mut g, Action::ChooseRevealedDiscard { object });
    settle(&mut g);
    assert_eq!(g.object_view(hand[2]).zone, Zone::Graveyard);
    chapter(&mut g, source, 3);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    aim(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert_eq!(g.object_view(hand[2]).zone, Zone::Exile);
    assert_eq!(g.object_view(small).zone, Zone::Exile);
    assert_eq!(g.object_view(grave).zone, Zone::Graveyard);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
}
