//! Hybrid, life, snow and counter payments. Verify the printed choices through play.
use crate::flows::{advance, apply_raw_and_index, attack, choose_targets};

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn exact_cost(g: &mut Game, payment: Mana, start: Action) {
    if let Some(i) = payment.iter().position(|x| *x > 0) {
        let mut short = payment;
        short[i] -= 1;
        g.state.players[0].mana = short;
        reject(g, start.clone());
    }
    g.state.players[0].mana = payment;
    apply_raw_and_index(g, start);
}

const Q: Player = Player::P1;
const W: Mana = [1, 0, 0, 0, 0, 0];
const U: Mana = [0, 1, 0, 0, 0, 0];
const R: Mana = [0, 0, 0, 1, 0, 0];
const G: Mana = [0, 0, 0, 0, 1, 0];

fn colored_options([left, right]: [usize; 2], count: u32) -> impl Iterator<Item = Mana> {
    (0..=count).map(move |n| {
        let mut m = [0; 6];
        m[left] = n;
        m[right] = count - n;
        m
    })
}
fn hybrid_ability(g: &mut Game, card: CardId, mana: Mana) {
    exact_cost(g, mana, activate(card, 0));
    let index = g
        .observe(P)
        .cost_choices
        .into_iter()
        .find(|c| c.cost.colored == mana)
        .unwrap()
        .index;
    apply_raw_and_index(g, Action::ChooseActivationCost { cost: index });
}
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn every_hybrid_combination_pays_for_the_same_boost() {
    for (name, colors, count, delta, printed) in [
        ("Blistering Dieflyn", [2, 3], 1, (1, 0), Keywords::FLYING),
        ("Foxfire Oak", [3, 4], 3, (3, 0), Keywords::NONE),
        ("Frostburn Weird", [1, 3], 1, (1, -1), Keywords::NONE),
        ("Loch Korrigan", [1, 2], 1, (1, 1), Keywords::NONE),
        ("Parapet Watchers", [0, 1], 1, (0, 1), Keywords::NONE),
        ("Rune-Cervin Rider", [4, 0], 2, (1, 1), Keywords::FLYING),
        ("Stream Hopper", [1, 3], 1, (0, 0), Keywords::NONE),
    ] {
        for mana in colored_options(colors, count) {
            let mut g = scenario(P);
            let id = put(&mut g, P, name, Zone::Battlefield);
            let base = stats(&g, id);
            assert_eq!(g.keywords(id), printed);
            hybrid_ability(&mut g, id, mana);
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.state.players[0].mana, [0; 6]);
            assert_eq!(
                stats(&g, id),
                (base.0 + delta.0, base.1 + delta.1),
                "{name}"
            );
            if name == "Stream Hopper" {
                assert_eq!(g.keywords(id), Keywords::FLYING);
            }
            g.begin_step(Step::Cleanup);
            g.finish_cleanup();
            assert_eq!(stats(&g, id), base);
            assert_eq!(g.keywords(id), printed);
        }
    }
}
#[test]
fn hybrid_casts_cover_every_combination_of_colored_symbols() {
    for (name, colors, count, generic) in [
        ("Frostburn Weird", [1, 3], 2, 0),
        ("Stream Hopper", [1, 3], 1, 0),
        ("Dimir Guildmage", [1, 2], 2, 0),
        ("Duergar Assailant", [3, 0], 1, 0),
        ("Elvish Hexhunter", [4, 0], 1, 0),
        ("Lurking Informant", [1, 2], 1, 1),
        ("Minister of Impediments", [0, 1], 1, 2),
        ("Sootstoke Kindler", [2, 3], 1, 1),
        ("Wild Cantor", [3, 4], 1, 0),
        ("Judge's Familiar", [0, 1], 1, 0),
    ] {
        for colored in colored_options(colors, count) {
            let mut g = scenario(P);
            let card = put(&mut g, P, name, Zone::Hand);
            g.state.players[0].mana = [0, 0, 0, 0, 0, count + generic];
            reject(&mut g, Action::AnnounceCast { card });
            g.state.players[0].mana = colored;
            g.state.players[0].mana[5] = generic;
            act(&mut g, Action::AnnounceCast { card });
            let cost = g
                .observe(P)
                .cost_choices
                .into_iter()
                .find(|c| c.cost.colored == colored && c.cost.generic == generic)
                .unwrap()
                .index;
            apply_raw_and_index(&mut g, Action::ChooseSpellCost { cost });
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.state.players[0].mana, [0; 6]);
            assert!(g.on_battlefield(card), "{name}");
        }
    }
}
#[test]
fn hybrid_creatures_specialize_by_target_and_cost() {
    let mut g = scenario(P);
    let mage = put(&mut g, P, "Dimir Guildmage", Zone::Battlefield);
    let top = put(&mut g, Q, "Opt", Zone::Library);
    put(&mut g, Q, "Forest", Zone::Hand);
    for (index, payment) in [(0, [0, 1, 0, 0, 0, 3]), (1, [0, 0, 1, 0, 0, 3])] {
        g.state.step = Step::End;
        g.state.players[0].mana = payment;
        reject(&mut g, activate(mage, index));
        g.state.step = Step::Main1;
        exact_cost(&mut g, payment, activate(mage, index));
        choose_targets(&mut g, &[Target::Player(Q)]);
        pay(&mut g);
        if index == 1 {
            passes(&mut g);
            assert_eq!(g.actor(), Some(Q));
            act(&mut g, Action::Discard { card: top });
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(top).zone,
            if index == 0 {
                Zone::Hand
            } else {
                Zone::Graveyard
            }
        );
    }
    let mut g = scenario(P);
    let id = put(&mut g, P, "Duergar Assailant", Zone::Battlefield);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    reject(&mut g, activate(id, 0));
    attack(&mut g, attacker);
    act(&mut g, activate(id, 0));
    choose_targets(&mut g, &[Target::Card(attacker)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert_eq!(g.object_view(attacker).damage, 1);
    for mana in [G, W] {
        let mut g = scenario(P);
        let id = put(&mut g, P, "Elvish Hexhunter", Zone::Battlefield);
        let good = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
        hybrid_ability(&mut g, id, mana);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
        choose_targets(&mut g, &[Target::Card(good)]);
        pay(&mut g);
        settle(&mut g);
        for card in [id, good] {
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        }
    }
    let mut g = scenario(P);
    let id = put(&mut g, P, "Lurking Informant", Zone::Battlefield);
    let below = put(&mut g, Q, "Island", Zone::Library);
    let top = put(&mut g, Q, "Shock", Zone::Library);
    exact_cost(&mut g, [0, 0, 0, 0, 0, 2], activate(id, 0));
    choose_targets(&mut g, &[Target::Player(Q)]);
    pay(&mut g);
    passes(&mut g);
    assert!(g.object_view(id).tapped);
    assert!(g.observe(Q).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: below });
    let mut kept = g.clone();
    act(&mut kept, Action::FinishLibrarySelection);
    settle(&mut kept);
    assert_eq!(kept.state.players[1].library.last(), Some(&top));
    apply_raw_and_index(&mut g, Action::SelectLibrary { card: top });
    act(&mut g, Action::FinishLibrarySelection);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Graveyard);
    let mut g = scenario(P);
    let minister = put(&mut g, P, "Minister of Impediments", Zone::Battlefield);
    let kindler = put(&mut g, P, "Sootstoke Kindler", Zone::Battlefield);
    let red = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    assert_eq!(g.keywords(kindler), Keywords::HASTE);
    for card in [minister, kindler] {
        act(&mut g, activate(card, 0));
        if card == kindler {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(minister),
                },
            );
        }
        choose_targets(&mut g, &[Target::Card(red)]);
        pay(&mut g);
        settle(&mut g);
        assert!(g.object_view(card).tapped);
    }
    assert!(g.object_view(red).tapped);
    assert_eq!(g.keywords(red), Keywords::HASTE);
    for i in 0..5 {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Wild Cantor", Zone::Battlefield);
        let mut production = [0; 6];
        production[i] = 1;
        g.state.players[0].mana = [0; 6];
        apply_raw_and_index(
            &mut g,
            Action::ActivateMana {
                card,
                ability: 0,
                production,
                payment: [0; 6],
                counter_payment: Counters::default(),
            },
        );
        assert_eq!(g.state.players[0].mana, production);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn souleaters_trade_two_life_for_a_colored_symbol() {
    for (name, color, gain) in [
        ("Blinding Souleater", W, Keywords::NONE),
        ("Immolating Souleater", R, Keywords::NONE),
        ("Insatiable Souleater", G, Keywords::TRAMPLE),
        ("Trespassing Souleater", U, Keywords::CANT_BE_BLOCKED),
    ] {
        for route in [
            ActivationCostRoute::Printed,
            ActivationCostRoute::PhyrexianLife,
        ] {
            let mut g = scenario(P);
            let card = put(&mut g, P, name, Zone::Battlefield);
            let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
            let life = route == ActivationCostRoute::PhyrexianLife;
            g.state.players[0].mana = if life { [0; 6] } else { color };
            let base = stats(&g, card);
            act(&mut g, activate(card, 0));
            let cost = g
                .observe(P)
                .cost_choices
                .into_iter()
                .find(|c| c.activation_route == Some(route))
                .unwrap()
                .index;
            apply_raw_and_index(&mut g, Action::ChooseActivationCost { cost });
            let tap = color == W;
            if tap {
                choose_targets(&mut g, &[Target::Card(victim)]);
            }
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.state.players[0].mana, [0; 6]);
            assert_eq!(g.state.players[0].life, if life { 18 } else { 20 });
            assert_eq!(g.object_view(victim).tapped, tap);
            assert_eq!(g.object_view(card).tapped, tap);
            assert_eq!(stats(&g, card), (base.0 + i128::from(color == R), base.1));
            assert_eq!(g.keywords(card), gain);
        }
    }
}

fn snow(g: &mut Game) {
    let card = put(g, P, "Snow-Covered Forest", Zone::Battlefield);
    act(g, Action::TapMana { card });
}
#[test]
fn snow_activations_require_mana_from_snow_sources() {
    for (name, index, delta, gain, once) in [
        ("Boreal Centaur", 0, 1, Keywords::NONE, true),
        ("Boreal Griffin", 0, 0, Keywords::FIRST_STRIKE, false),
        ("Chilling Shade", 0, 1, Keywords::NONE, false),
        ("Frostwalla", 0, 2, Keywords::NONE, true),
        ("Goblin Rimerunner", 1, 0, Keywords::HASTE, false),
        ("Thermopod", 0, 0, Keywords::HASTE, false),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Battlefield);
        assert!(g.object_view(id).snow);
        let base = stats(&g, id);
        let printed = g.keywords(id);
        reject(&mut g, activate(id, index));
        g.state.players[0].mana = [0; 6];
        snow(&mut g);
        apply_raw_and_index(&mut g, activate(id, index));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(stats(&g, id), (base.0 + delta, base.1 + delta));
        assert_eq!(g.keywords(id), printed.union(gain));
        snow(&mut g);
        assert_eq!(g.legal_actions().contains(&activate(id, index)), !once);
    }
    let mut g = scenario(P);
    let id = put(&mut g, P, "Ohran Yeti", Zone::Battlefield);
    let tender = put(&mut g, Q, "Rime Tender", Zone::Battlefield);
    let normal = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    reject(&mut g, activate(id, 0));
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    snow(&mut g);
    act(&mut g, activate(id, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(normal),
        },
    );
    choose_targets(&mut g, &[Target::Card(tender)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.keywords(tender), Keywords::FIRST_STRIKE);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let tender = put(&mut g, P, "Rime Tender", Zone::Battlefield);
    let land = put(&mut g, Q, "Snow-Covered Forest", Zone::Battlefield);
    g.state.objects[land as usize].tapped = true;
    act(&mut g, activate(tender, 0));
    for invalid in [normal, tender] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    choose_targets(&mut g, &[Target::Card(land)]);
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(tender).tapped);
    assert!(!g.object_view(land).tapped);
    let card = put(&mut g, P, "Thermopod", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceMana {
            card,
            ability: 1,
            counter_payment: Counters::default(),
            production: R,
        },
    );
    let object = g.object_ref(id);
    apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].mana, R);
    let runner = put(&mut g, P, "Goblin Rimerunner", Zone::Battlefield);
    act(&mut g, activate(runner, 0));
    choose_targets(&mut g, &[Target::Card(normal)]);
    pay(&mut g);
    settle(&mut g);
    attack(&mut g, card);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            attacker: card,
            blocker: normal,
        },
    );
}

#[test]
fn removing_counters_pays_before_the_ability_resolves() {
    for (name, enters, payment, target) in [
        ("Spike Colony", 4, [0, 0, 0, 0, 0, 2], "Bear Cub"),
        ("Spike Drone", 1, [0, 0, 0, 0, 0, 2], "Bear Cub"),
        ("Spike Worker", 2, [0, 0, 0, 0, 0, 2], "Bear Cub"),
        ("Festercreep", 1, [0, 0, 1, 0, 0, 1], "Bear Cub"),
        ("Shinewend", 1, [1, 0, 0, 0, 0, 1], "Glorious Anthem"),
        ("Wickerbough Elder", 1, G, "Glorious Anthem"),
        ("Wickerbough Elder", 1, G, "Short Bow"),
        ("Stingmoggie", 2, [0, 0, 0, 1, 0, 3], "Forest"),
        ("Stingmoggie", 2, [0, 0, 0, 1, 0, 3], "Short Bow"),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let victim = put(&mut g, Q, target, Zone::Battlefield);
        let friend = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        cast(&mut g, card, None);
        settle(&mut g);
        let elder = name == "Wickerbough Elder";
        let kind = if elder {
            CounterKind::MinusOne
        } else {
            CounterKind::PlusOne
        };
        assert_eq!(g.counter_count(card, kind), enters);
        reject(&mut g, activate(card, 0));
        let action = Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::of(kind, 1),
        };
        exact_cost(&mut g, payment, action);
        if name != "Festercreep" {
            if target != "Bear Cub" {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(friend),
                    },
                );
            }
            choose_targets(&mut g, &[Target::Card(victim)]);
        }
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(g.object_view(victim).zone, Zone::Battlefield);
        if elder || enters > 1 {
            assert_eq!(g.counter_count(card, kind), enters - 1);
        } else {
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        }
        settle(&mut g);
        if name == "Festercreep" {
            assert_eq!(stats(&g, victim), (1, 1));
            assert_eq!(stats(&g, friend), (1, 1));
        } else if target == "Bear Cub" {
            assert_eq!(g.counter_count(victim, kind), 1);
            assert_eq!(stats(&g, victim), (3, 3));
        } else {
            assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        }
        if elder {
            assert_eq!(stats(&g, card), (4, 4));
        }
    }
}
#[test]
fn counterspells_check_the_spell_and_offer_its_controller_payment() {
    for (name, payment, tax, sacrifice) in [
        ("Disruptive Student", [0; 6], 1, false),
        ("Judge's Familiar", [0; 6], 1, true),
        ("Spiketail Drakeling", [0; 6], 2, true),
        ("Spiketail Hatchling", [0; 6], 1, true),
        ("Vodalian Mage", U, 1, false),
        ("Wizard Replica", U, 2, true),
        ("Soulsworn Jury", [0, 1, 0, 0, 0, 1], 0, true),
    ] {
        for creature in [true, false] {
            let mut g = scenario(Q);
            let id = put(&mut g, P, name, Zone::Battlefield);
            let spell = if creature { "Bear Cub" } else { "Shock" };
            let target = if creature {
                None
            } else {
                Some(Target::Player(P))
            };
            let victim = put(&mut g, Q, spell, Zone::Hand);
            cast(&mut g, victim, target);
            act(&mut g, Action::Pass);
            if (name == "Judge's Familiar" && creature) || (tax == 0 && !creature) {
                reject(&mut g, activate(id, 0));
                continue;
            }
            exact_cost(&mut g, payment, activate(id, 0));
            choose_targets(&mut g, &[Target::Spell(victim)]);
            pay(&mut g);
            if sacrifice {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            } else {
                assert!(g.object_view(id).tapped);
            }
            g.state.players[1].mana = [0, 0, 0, 0, 0, tax];
            passes(&mut g);
            if tax > 0 {
                assert_eq!(g.actor(), Some(Q));
                let mut branch = g.clone();
                choose(&mut branch, |a| {
                    matches!(a, Action::PayResolutionMana { .. })
                });
                settle(&mut branch);
                assert_eq!(branch.state.players[1].mana, [0; 6]);
                if creature {
                    assert!(branch.on_battlefield(victim));
                } else {
                    assert_eq!(branch.state.players[0].life, 18);
                }
                apply_raw_and_index(&mut g, Action::DeclineResolutionMana);
            }
            settle(&mut g);
            assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
            assert_eq!(g.state.players[0].life, 20);
        }
    }
}
