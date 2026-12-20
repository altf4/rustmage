//! Casting, entering, activating and fighting with ELD's colorless permanents.
use crate::common::*;

fn resolve(g: &mut Game, name: &str) -> CardId {
    let id = put(g, P0, name, Zone::Hand);
    cast(g, id, None);
    settle(g);
    id
}
fn finish_cost(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn click(g: &mut Game, source: CardId, ability: u16) {
    act(g, activate(source, ability));
    finish_cost(g);
    settle(g);
}

#[test]
fn servants_draw_and_walkers_grow_only_for_three_mana_of_one_color() {
    for (name, printed) in [("Clockwork Servant", (2, 3)), ("Henge Walker", (2, 2))] {
        for mana in [
            [3, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 3, 0],
            [0, 0, 0, 0, 2, 1],
            [1, 1, 0, 1, 0, 0],
            [0, 0, 0, 0, 0, 3],
        ] {
            let mut g = scenario(P0);
            g.state.players[0].mana = mana;
            let source = resolve(&mut g, name);
            let adamant = mana[..5].contains(&3);
            let counters = u64::from(adamant && name == "Henge Walker");
            assert_eq!(
                g.state.players[0].cards_drawn_this_turn,
                u64::from(adamant && name == "Clockwork Servant")
            );
            assert_eq!(g.counter_count(source, CounterKind::PlusOne), counters);
            assert_eq!(
                stats(&g, source),
                (
                    printed.0 + i128::from(counters),
                    printed.1 + i128::from(counters)
                )
            );
            g.move_object(source, Zone::Exile);
            g.move_object(source, Zone::Battlefield);
            g.prepare_triggers();
            assert!(g.state.stack.is_empty());
            assert_eq!(stats(&g, source), printed);
        }
    }
}

#[test]
fn drawbridge_haste_enables_a_new_tap_ability_but_not_later_creatures() {
    let mut g = scenario(P0);
    let bridge = put(&mut g, P0, "Crashing Drawbridge", Zone::Battlefield);
    let other = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let new = resolve(&mut g, "Crashing Drawbridge");
    assert_eq!(stats(&g, new), (0, 4));
    assert!(g.keywords(new).contains(Keywords::DEFENDER));
    reject(&mut g, activate(new, 0));
    click(&mut g, bridge, 0);
    assert!(g.object_view(bridge).tapped);
    assert!(g.legal_actions().contains(&activate(new, 0)));
    let late = resolve(&mut g, "Henge Walker");
    for id in [bridge, new, other, late] {
        assert_eq!(
            g.keywords(id).contains(Keywords::HASTE),
            id == bridge || id == new
        );
    }
    g.finish_cleanup();
    assert!(!g.keywords(new).contains(Keywords::HASTE));
}

#[test]
fn two_summoning_sick_mice_can_crew_their_carriage_together() {
    let mut g = scenario(P0);
    let carriage = resolve(&mut g, "Enchanted Carriage");
    assert!(!g.is_creature(carriage));
    let mice = tokens(&g, P0);
    assert_eq!(mice.len(), 2);
    branch(&mut g, activate(carriage, 0));
    assert_eq!(g.observe(P0).crew_choice.unwrap().minimum, 2);
    for mouse in &mice {
        assert!(mouse.has_subtype("Mouse") && mouse.summoning_sick);
        assert_eq!((mouse.power, mouse.toughness, mouse.colors), (1, 1, 1));
        reject(&mut g, Action::FinishCrew);
        branch(
            &mut g,
            Action::ChooseCrewer {
                object: mouse.reference,
            },
        );
    }
    act(&mut g, Action::FinishCrew);
    assert!(mice.iter().all(|m| g.object_view(m.id).tapped));
    settle(&mut g);
    assert!(g.is_creature(carriage));
    assert_eq!(stats(&g, carriage), (4, 4));
    g.finish_cleanup();
    assert!(!g.is_creature(carriage));
}

#[test]
fn puppet_and_prophet_scry_privately_then_puppet_exiles_itself_as_a_cost() {
    for (name, n, body) in [
        ("Inquisitive Puppet", 1, (0, 2)),
        ("Prophet of the Peak", 2, (5, 5)),
    ] {
        let mut g = scenario(P0);
        let id = put(&mut g, P0, name, Zone::Hand);
        let first = put(&mut g, P0, "Island", Zone::Library);
        let top = put(&mut g, P0, "Swamp", Zone::Library);
        cast(&mut g, id, None);
        pass_pair(&mut g);
        assert_eq!(stats(&g, id), body);
        pass_pair(&mut g);
        assert_eq!(g.observe(P0).library_choice.unwrap().remaining.len(), n);
        assert!(g.observe(P1).library_choice.is_none());
        branch(
            &mut g,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Bottom,
            },
        );
        if n == 2 {
            branch(
                &mut g,
                Action::ArrangeLibrary {
                    card: first,
                    destination: LibraryDestination::Top,
                },
            );
        }
        settle(&mut g);
        assert_eq!(g.top_library_card(P0), Some(first));
        assert_eq!(g.state.players[0].library.first(), Some(&top));
        if n == 1 {
            g.state.players[0].mana = [0; 6];
            branch(&mut g, activate(id, 0));
            finish_cost(&mut g);
            assert_eq!(g.object_view(id).zone, Zone::Exile);
            assert!(tokens(&g, P0).is_empty());
            settle(&mut g);
            let people = tokens(&g, P0);
            assert_eq!(people.len(), 1);
            let o = &people[0];
            assert!(o.has_subtype("Human"));
            assert_eq!((o.power, o.toughness, o.colors), (1, 1, 1));
        }
    }
}

#[test]
fn paid_pumps_stack_and_keep_can_attack_with_defender_for_one_turn() {
    for (name, mana, printed, per_use, keyword) in [
        ("Jousting Dummy", 3, (2, 1), (1, 0), Keywords::NONE),
        ("Locthwain Gargoyle", 4, (0, 3), (2, 0), Keywords::FLYING),
        ("Roving Keep", 7, (5, 7), (2, 0), Keywords::TRAMPLE),
    ] {
        let mut g = scenario(P0);
        let card = put(&mut g, P0, name, Zone::Battlefield);
        let attack = Action::Attack { card };
        let can_attack = |mut child: Game| {
            child.state.step = Step::Attackers;
            child.state.pending = Pending::Attackers;
            child.legal_actions().contains(&attack)
        };
        assert_eq!(stats(&g, card), printed);
        assert_eq!(can_attack(g.clone()), name != "Roving Keep");
        g.state.players[0].mana = [0, 0, 0, 0, 0, mana - 1];
        reject(&mut g, activate(card, 0));
        g.state.players[0].mana[5] = mana * 2;
        for n in 1..=2 {
            click(&mut g, card, 0);
            assert_eq!(
                stats(&g, card),
                (printed.0 + n * per_use.0, printed.1 + n * per_use.1)
            );
            assert!(g.keywords(card).contains(keyword));
            assert!(can_attack(g.clone()));
        }
        assert_eq!(g.state.players[0].mana, [0; 6]);
        if name == "Roving Keep" {
            assert!(g.keywords(card).contains(Keywords::DEFENDER));
        }
        g.finish_cleanup();
        assert_eq!(stats(&g, card), printed);
        if keyword != Keywords::NONE {
            assert!(!g.keywords(card).contains(keyword));
        }
        if name == "Roving Keep" {
            g.state.active = P0;
            assert!(!can_attack(g));
        }
    }
}

#[test]
fn scalding_cauldron_sacrifices_before_dealing_three_to_one_creature() {
    let mut g = scenario(P0);
    let source = resolve(&mut g, "Scalding Cauldron");
    let victim = put(&mut g, P1, "Crashing Drawbridge", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    branch(&mut g, activate(source, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P1),
        },
    );
    reject(&mut g, target(source));
    aim(&mut g, Target::Card(victim));
    pay(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(g.object_view(victim).damage, 0);
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Hand);
    stale.move_object(victim, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(victim).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 3);
}

#[test]
fn shambling_suit_counts_the_artifact_enchantment_union_in_every_zone() {
    let mut g = scenario(P0);
    let suit = put(&mut g, P0, "Shambling Suit", Zone::Hand);
    let provider = put(&mut g, P0, "Encroaching Mycosynth", Zone::Battlefield);
    let enchantment = put(&mut g, P0, "Phyrexian Arena", Zone::Battlefield);
    let relic = put(&mut g, P0, "Henge Walker", Zone::Battlefield);
    put(&mut g, P1, "Henge Walker", Zone::Battlefield);
    assert_eq!(stats(&g, suit), (3, 3));
    cast(&mut g, suit, None);
    settle(&mut g);
    assert_eq!(stats(&g, suit), (4, 3));
    g.move_object(enchantment, Zone::Graveyard);
    assert_eq!(stats(&g, suit), (3, 3));
    g.move_object(provider, Zone::Hand);
    assert_eq!(stats(&g, suit), (2, 3));
    g.move_object(suit, Zone::Graveyard);
    assert_eq!(stats(&g, suit), (1, 3));
    g.move_object(relic, Zone::Exile);
    assert_eq!(stats(&g, suit), (0, 3));
}

#[test]
fn stonecoil_enters_with_x_counters_and_protection_from_multicolored() {
    for x in [0, 4] {
        let mut g = scenario(P0);
        let snake = put(&mut g, P0, "Stonecoil Serpent", Zone::Hand);
        g.state.players[0].mana = [0, 0, 0, 0, 0, x];
        branch(&mut g, Action::AnnounceCast { card: snake });
        reject(&mut g, Action::ChooseX { value: x + 1 });
        branch(&mut g, Action::ChooseX { value: x });
        finish_cost(&mut g);
        settle(&mut g);
        if x == 0 {
            assert_eq!(g.object_view(snake).zone, Zone::Graveyard);
            continue;
        }
        assert_eq!(stats(&g, snake), (4, 4));
        assert_eq!(g.counter_count(snake, CounterKind::PlusOne), 4);
        assert!(
            g.keywords(snake)
                .contains(Keywords::TRAMPLE.union(Keywords::REACH))
        );
        let gold = put(&mut g, P1, "Lightning Helix", Zone::Hand);
        let red = put(&mut g, P1, "Shock", Zone::Hand);
        let blocker = put(&mut g, P1, "Glissa Sunslayer", Zone::Battlefield);
        let ordinary = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
        // Untargeted damage is still subject to protection.
        let hit = DamageEvent {
            source: g.damage_source(blocker),
            target: Target::Card(snake),
            amount: 3,
            combat: true,
            preventable: true,
        };
        g.apply_damage_batch(&[hit]);
        g.advance_replacements(false);
        assert_eq!(g.object_view(snake).damage, 0);
        act(&mut g, Action::Pass);
        act(&mut g, Action::AnnounceCast { card: gold });
        reject(&mut g, target(snake));
        aim(&mut g, Target::Player(P0));
        pay(&mut g);
        settle(&mut g);
        act(&mut g, Action::Pass);
        cast(&mut g, red, Some(Target::Card(snake)));
        settle(&mut g);
        assert_eq!(g.object_view(snake).damage, 2);
        g.state.objects[snake as usize].summoning_sick = false;
        attack(&mut g, &[snake]);
        pass_pair(&mut g);
        reject(
            &mut g,
            Action::Block {
                blocker,
                attacker: snake,
            },
        );
        branch(
            &mut g,
            Action::Block {
                blocker: ordinary,
                attacker: snake,
            },
        );
    }
}

#[test]
fn rack_moves_one_counter_at_sorcery_speed_without_minting_missing_counters() {
    let mut g = scenario(P0);
    let rack = resolve(&mut g, "Weapon Rack");
    let them = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    assert_eq!(g.counter_count(rack, CounterKind::PlusOne), 3);
    g.state.step = Step::Upkeep;
    reject(&mut g, activate(rack, 0));
    g.state.step = Step::Main1;
    branch(&mut g, activate(rack, 0));
    reject(&mut g, target(rack));
    aim(&mut g, Target::Card(them));
    finish_cost(&mut g);
    assert!(g.object_view(rack).tapped);
    assert_eq!(g.counter_count(rack, CounterKind::PlusOne), 3);
    let mut gone = g.clone();
    gone.move_object(rack, Zone::Hand);
    settle(&mut gone);
    assert_eq!(stats(&gone, them), (2, 2));
    let mut empty = g.clone();
    empty.state.objects[rack as usize].counters.plus_one = 0;
    settle(&mut empty);
    assert_eq!(stats(&empty, them), (2, 2));
    settle(&mut g);
    assert_eq!(g.counter_count(rack, CounterKind::PlusOne), 2);
    assert_eq!(stats(&g, them), (3, 3));
}
