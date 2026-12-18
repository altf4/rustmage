//! Lore, linked choices, timed spell taxes and loyalty payments.
use super::a_constellation::{soldiers, target, tokens};
use super::a_creatures::{activation, cleanup, passes};
use super::a_grave::{play, search_to_hand};
use super::a_spells::{escape, scry_two};
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{CardName, cards::*, engine::*};

fn chapter(g: &mut Game, saga: CardId, n: u64) {
    assert_eq!(g.counter_count(saga, CounterKind::Lore), n - 1);
    g.begin_step(Step::Main1);
    g.prepare_triggers();
    assert_eq!(g.counter_count(saga, CounterKind::Lore), n);
    assert!(g.on_battlefield(saga));
}

#[test]
fn meletis_finds_only_basic_plains_then_makes_a_defender_and_gains_life() {
    let p = Player::P1;
    let mut g = scenario(p);
    let plains = put(&mut g, p, "Plains", Zone::Library);
    let snow = put(&mut g, p, "Snow-Covered Plains", Zone::Library);
    let dual = put(&mut g, p, "Hallowed Fountain", Zone::Library);
    let island = put(&mut g, p, "Island", Zone::Library);
    let saga = play(&mut g, p, "The Birth of Meletis");
    assert_eq!(g.counter_count(saga, CounterKind::Lore), 1);
    passes(&mut g);
    search_to_hand(&mut g.clone(), p, snow, &[dual, island]);
    search_to_hand(&mut g, p, plains, &[dual, island]);
    settle(&mut g);
    chapter(&mut g, saga, 2);
    settle(&mut g);
    let walls = tokens(&g, p, 10353);
    assert_eq!(walls.len(), 1);
    let wall = &walls[0];
    assert_eq!(
        (wall.power, wall.toughness, wall.colors, wall.kinds),
        (0, 4, 0, 1 | 16)
    );
    assert!(wall.has_subtype("Wall") && g.keywords(wall.id).contains(Keywords::DEFENDER));
    chapter(&mut g, saga, 3);
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE + 2);
    assert_eq!(g.object_view(saga).zone, Zone::Graveyard);
}

#[test]
fn kiora_freezes_the_original_nonlands_and_steals_an_opposing_permanent_indefinitely() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let land = put(&mut g, q, "Island", Zone::Battlefield);
    let guard = put(&mut g, q, "Copper Host Crusher", Zone::Battlefield);
    assert!(g.keywords(guard).contains(Keywords::HEXPROOF));
    let enchant = put(&mut g, q, "Glorious Anthem", Zone::Battlefield);
    g.tap_objects(&[enchant]);
    let saga = play(&mut g, p, "Kiora Bests the Sea God");
    settle(&mut g);
    let group = tokens(&g, p, 10346);
    assert_eq!(group.len(), 1);
    let beast = &group[0];
    assert_eq!((beast.power, beast.toughness, beast.colors), (8, 8, 2));
    assert!(beast.has_subtype("Kraken") && g.keywords(beast.id).contains(Keywords::HEXPROOF));
    chapter(&mut g, saga, 2);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    aim(&mut g, Target::Player(q));
    settle(&mut g);
    for id in [guard, enchant] {
        assert!(g.object_view(id).tapped);
    }
    for id in [land, beast.id, saga] {
        assert!(!g.object_view(id).tapped);
    }
    let late = put(&mut g, q, "Bear Cub", Zone::Battlefield);
    g.tap_objects(&[late]);
    cleanup(&mut g);
    assert!(g.object_view(guard).tapped && g.object_view(enchant).tapped);
    assert!(!g.object_view(late).tapped);
    cleanup(&mut g);
    chapter(&mut g, saga, 3);
    reject(&mut g, target(saga));
    reject(&mut g, target(guard));
    let mut land_branch = g.clone();
    land_branch.tap_objects(&[land]);
    aim(&mut land_branch, Target::Card(land));
    settle(&mut land_branch);
    assert_eq!(land_branch.object_view(land).controller, p);
    assert!(!land_branch.object_view(land).tapped);
    aim(&mut g, Target::Card(enchant));
    settle(&mut g);
    assert_eq!(g.object_view(saga).zone, Zone::Graveyard);
    assert_eq!(g.object_view(enchant).controller, p);
    assert!(!g.object_view(enchant).tapped);
    assert_eq!(stats(&g, beast.id), (9, 9));
    cleanup(&mut g);
    assert_eq!(g.object_view(enchant).controller, p);
    assert!(!g.object_view(guard).tapped);
}

#[test]
fn prophecy_remembers_the_chosen_name_rewards_one_matching_cast_and_looks_privately() {
    let p = Player::P1;
    let mut g = scenario(p);
    let saga = play(&mut g, p, "Medomai's Prophecy");
    passes(&mut g);
    scry_two(&mut g, p);
    settle(&mut g);
    chapter(&mut g, saga, 2);
    passes(&mut g);
    let name = |s| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(s).unwrap()),
    };
    let mut land = g.clone();
    branch(&mut land, name("Plains"));
    settle(&mut land);
    assert_eq!(
        land.observe(p.other()).linked_card_names[0].name.as_str(),
        "Plains"
    );
    branch(&mut g, name("Shock"));
    settle(&mut g);
    let link = g.observe(p.other()).linked_card_names[0];
    assert_eq!(link.source, g.object_ref(saga));
    assert_eq!(link.name.as_str(), "Shock");
    let shock = |g: &mut Game| {
        let card = put(g, p, "Shock", Zone::Hand);
        cast(g, card, Some(Target::Player(p.other())));
    };
    let mut previous = g.clone();
    previous.state.players[p.index()].mana = [8; 6];
    shock(&mut previous);
    settle(&mut previous);
    chapter(&mut previous, saga, 3);
    settle(&mut previous);
    previous.state.players[p.index()].mana = [8; 6];
    shock(&mut previous);
    settle(&mut previous);
    assert_eq!(previous.state.players[p.index()].cards_drawn_this_turn, 0);
    cleanup(&mut g);
    cleanup(&mut g);
    chapter(&mut g, saga, 3);
    settle(&mut g);
    g.state.players[p.index()].mana = [8; 6];
    play(&mut g, p, "Bear Cub");
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    shock(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    settle(&mut g);
    shock(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    cleanup(&mut g);
    cleanup(&mut g);
    put(&mut g, p, "Hill Giant", Zone::Library);
    put(&mut g, p.other(), "Island", Zone::Library);
    chapter(&mut g, saga, 4);
    settle(&mut g);
    assert_eq!(g.object_view(saga).zone, Zone::Graveyard);
    for who in [p, p.other()] {
        let top = g.top_library_card(who).unwrap();
        let view = g.observe(p).known_library_top[who.index()].unwrap();
        assert_eq!(view.card, g.object_view(top).card);
        assert!(g.observe(p.other()).known_library_top[who.index()].is_none());
    }
}

#[test]
fn elspeth_conquers_death_exiles_then_taxes_then_offers_either_counter_on_either_type() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let small = put(&mut g, q, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut g, q, "Glorious Anthem", Zone::Battlefield);
    let saga = play(&mut g, p, "Elspeth Conquers Death");
    reject(&mut g, target(own));
    reject(&mut g, target(small));
    aim(&mut g, Target::Card(victim));
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    chapter(&mut g, saga, 2);
    settle(&mut g);
    cleanup(&mut g);
    let mut removed = g.clone();
    removed.move_object(saga, Zone::Graveyard);
    let spell = put(&mut removed, q, "Shock", Zone::Hand);
    removed.state.players[q.index()].mana = [0, 0, 0, 1, 0, 1];
    reject(&mut removed, Action::AnnounceCast { card: spell });
    removed.state.players[q.index()].mana[5] = 2;
    cast(&mut removed, spell, Some(Target::Player(p)));
    assert_eq!(removed.state.players[q.index()].mana, [0; 6]);
    settle(&mut removed);

    g.state.players[q.index()].mana = [0, 1, 0, 0, 0, 1];
    play(&mut g, q, "Riptide Turtle");
    assert_eq!(g.state.players[q.index()].mana, [0; 6]);
    cleanup(&mut g);
    assert_eq!(g.observe(q).opposing_noncreature_tax_until_next_turn, None);
    let stranger = put(&mut g, q, "Bear Cub", Zone::Graveyard);
    let other = put(&mut g, p, "Glorious Anthem", Zone::Graveyard);
    let creature = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let walker = put(&mut g, p, "Elspeth, Sun's Nemesis", Zone::Graveyard);
    chapter(&mut g, saga, 3);
    reject(&mut g, target(stranger));
    reject(&mut g, target(other));
    for id in [creature, walker] {
        let mut selected = g.clone();
        let old = selected.object_ref(id);
        aim(&mut selected, Target::Card(id));
        passes(&mut selected);
        assert!(selected.on_battlefield(id));
        assert_eq!(
            selected.counter_count(id, CounterKind::Loyalty),
            if id == walker { 5 } else { 0 }
        );
        reject(
            &mut selected,
            Action::ChooseEntrantCounterKind {
                object: old,
                counter: CounterKind::PlusOne,
            },
        );
        let object = selected.object_ref(id);
        for counter in [CounterKind::PlusOne, CounterKind::Loyalty] {
            let mut child = selected.clone();
            branch(
                &mut child,
                Action::ChooseEntrantCounterKind { object, counter },
            );
            settle(&mut child);
            assert_eq!(
                child.counter_count(id, counter),
                selected.counter_count(id, counter) + 1
            );
            assert_eq!(child.object_view(saga).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn eidolons_tax_only_opposing_loyalty_and_elspeth_spends_loyalty_once_per_turn() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spirit = play(&mut g, p, "Eidolon of Obstruction");
    assert!(g.keywords(spirit).contains(Keywords::FIRST_STRIKE));
    let walker = play(&mut g, p, "Elspeth, Sun's Nemesis");
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
    g.state.players[p.index()].mana = [0; 6];
    let mut plus = g.clone();
    branch(&mut plus, activation(walker, 0));
    reject(&mut plus, target(enemy));
    let mut none = plus.clone();
    branch(&mut none, Action::FinishTargets);
    pay(&mut none);
    settle(&mut none);
    assert_eq!(none.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(stats(&none, ally), (2, 2));
    act(&mut plus, target(spirit));
    reject(&mut plus, target(spirit));
    aim(&mut plus, Target::Card(ally));
    pay(&mut plus);
    settle(&mut plus);
    assert_eq!(stats(&plus, spirit), (4, 2));
    assert_eq!(stats(&plus, ally), (4, 3));
    reject(&mut plus, activation(walker, 1));
    cleanup(&mut plus);
    assert_eq!(stats(&plus, ally), (2, 2));
    let mut army = g.clone();
    act(&mut army, activation(walker, 1));
    pay(&mut army);
    soldiers(&army, p, 0);
    settle(&mut army);
    soldiers(&army, p, 2);
    assert_eq!(army.counter_count(walker, CounterKind::Loyalty), 3);

    for _ in 0..2 {
        put(
            &mut g,
            p.other(),
            "Eidolon of Obstruction",
            Zone::Battlefield,
        );
    }
    g.state.players[p.index()].mana[5] = 1;
    reject(&mut g, activation(walker, 2));
    g.state.players[p.index()].mana[5] = 2;
    branch(&mut g, activation(walker, 2));
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 2);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE + 5);
    reject(&mut g, activation(walker, 2));
}

#[test]
fn elspeth_can_escape_after_spending_the_last_loyalty_and_activate_as_a_new_object() {
    let p = Player::P1;
    let mut g = scenario(p);
    let walker = play(&mut g, p, "Elspeth, Sun's Nemesis");
    act(&mut g, activation(walker, 2));
    pay(&mut g);
    settle(&mut g);
    cleanup(&mut g);
    cleanup(&mut g);
    g.begin_step(Step::Main1);
    g.prepare_triggers();
    reject(&mut g, activation(walker, 2));
    act(&mut g, activation(walker, 1));
    pay(&mut g);
    assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    settle(&mut g);
    soldiers(&g, p, 2);
    let fuel = [(); 4].map(|_| put(&mut g, p, "Forest", Zone::Graveyard));
    escape(&mut g, p, walker, None, [2, 0, 0, 0, 0, 4], &fuel);
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
    branch(&mut g, activation(walker, 1));
    pay(&mut g);
    settle(&mut g);
    soldiers(&g, p, 4);
}
