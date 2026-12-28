//! Restrictions, optional targets and live thresholds.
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
fn choose_material(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    apply_raw_and_index(g, Action::ChooseAdditionalCost { object });
}
fn committed(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert_eq!(g.state.stack.len(), 1);
}
fn invalid(g: &mut Game, id: CardId) {
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}
fn aim(g: &mut Game, id: CardId) {
    choose_targets(g, &[Target::Card(id)]);
}
fn ally(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Battlefield)
}
fn enemy(g: &mut Game, name: &str) -> CardId {
    put(g, Q, name, Zone::Battlefield)
}
fn generic(n: u32) -> Mana {
    [0, 0, 0, 0, 0, n]
}
#[test]
fn boosts_check_the_current_subtype_and_combat_status() {
    for (name, recipient, mana, dp, dt) in [
        ("Anaba Ancestor", "Minotaur Sureshot", [0; 6], 1, 1),
        ("Assembly-Worker", "Assembly-Worker", [0; 6], 1, 1),
        ("Crossroads Consecrator", "Civic Guildmage", G, 1, 1),
        ("Grassland Crusader", "Grassland Crusader", [0; 6], 2, 2),
        ("Grassland Crusader", "Llanowar Elves", [0; 6], 2, 2),
        ("One-Clown Band", "One-Clown Band", [0, 0, 0, 1, 0, 2], 2, 0),
    ] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let wrong = enemy(&mut g, "Bear Cub");
        let target = if mana == G {
            let human = ally(&mut g, recipient);
            reject(&mut g, activate(id, 0));
            attack(&mut g, human);
            human
        } else {
            enemy(&mut g, recipient)
        };
        let base = stats(&g, target);
        exact_cost(&mut g, mana, activate(id, 0));
        invalid(&mut g, wrong);
        if name == "Anaba Ancestor" || mana == G {
            invalid(&mut g, id);
        }
        aim(&mut g, target);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(stats(&g, target), (base.0 + dp, base.1 + dt), "{name}");
        assert_eq!(g.object_view(id).tapped, name != "One-Clown Band");
    }
    let mut g = scenario(P);
    let id = ally(&mut g, "Spurred Wolverine");
    let target = enemy(&mut g, "Bear Cub");
    reject(&mut g, activate(id, 0));
    let beast = ally(&mut g, "Chainflinger");
    act(&mut g, activate(id, 0));
    aim(&mut g, target);
    choose_material(&mut g, id);
    choose_material(&mut g, beast);
    committed(&mut g);
    settle(&mut g);
    assert!(g.object_view(id).tapped && g.object_view(beast).tapped);
    assert_eq!(g.keywords(target), Keywords::FIRST_STRIKE);
}
fn six(g: &mut Game) {
    for _ in 0..6 {
        put(g, P, "Forest", Zone::Graveyard);
    }
    put(g, Q, "Forest", Zone::Graveyard);
}
#[test]
fn threshold_modifiers_follow_live_graveyard_size() {
    for (name, dp, dt, grant) in [
        ("Cabal Initiate", 1, 2, Keywords::LIFELINK),
        ("Putrid Imp", 1, 1, Keywords::FLYING),
        ("Nantuko Calmer", 1, 1, Keywords::NONE),
        ("Werebear", 3, 3, Keywords::NONE),
    ] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let base = stats(&g, id);
        six(&mut g);
        assert_eq!(stats(&g, id), base);
        let seventh = if grant == Keywords::NONE {
            put(&mut g, P, "Island", Zone::Graveyard)
        } else {
            let card = put(&mut g, P, "Island", Zone::Hand);
            act(&mut g, activate(id, 0));
            choose_material(&mut g, card);
            committed(&mut g);
            settle(&mut g);
            card
        };
        assert_eq!(stats(&g, id), (base.0 + dp, base.1 + dt));
        let bonus = if name == "Putrid Imp" {
            Keywords::CANT_BLOCK
        } else {
            Keywords::NONE
        };
        assert_eq!(g.keywords(id), grant.union(bonus));
        g.move_object(seventh, Zone::Exile);
        assert_eq!(stats(&g, id), base);
        assert_eq!(g.keywords(id), grant);
        if name == "Nantuko Calmer" {
            let aura = enemy(&mut g, "Glorious Anthem");
            exact_cost(&mut g, G, activate(id, 0));
            aim(&mut g, aura);
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        if name == "Werebear" {
            g.state.players[0].mana = [0; 6];
            apply_raw_and_index(
                &mut g,
                Action::ActivateMana {
                    card: id,
                    ability: 0,
                    counter_payment: Counters::default(),
                    production: G,
                    payment: [0; 6],
                },
            );
            assert!(g.object_view(id).tapped);
            assert_eq!(g.state.players[0].mana, G);
        }
    }
}
#[test]
fn threshold_actions_require_seven_and_allow_exact_target_counts() {
    for (name, first, second) in [
        ("Cabal Torturer", [0, 0, 1, 0, 0, 0], [0, 0, 2, 0, 0, 3]),
        ("Chainflinger", [0, 0, 0, 1, 0, 1], [0, 0, 0, 1, 0, 2]),
        ("Nomad Decoy", W, [2, 0, 0, 0, 0, 0]),
        ("Krosan Restorer", [0; 6], [0; 6]),
    ] {
        let mut root = scenario(P);
        let id = ally(&mut root, name);
        let land = name == "Krosan Restorer";
        let targets = [0, 1, 2].map(|_| {
            let card = enemy(&mut root, if land { "Forest" } else { "Hill Giant" });
            root.state.objects[card as usize].tapped = land;
            card
        });
        six(&mut root);
        reject(&mut root, activate(id, 1));
        for (index, mana) in [(0, first), (1, second)] {
            let mut g = root.clone();
            if index == 1 {
                put(&mut g, P, "Island", Zone::Graveyard);
            }
            let n = if index == 0 {
                1
            } else if land {
                3
            } else if name == "Nomad Decoy" {
                2
            } else {
                1
            };
            exact_cost(&mut g, mana, activate(id, index));
            let selected = targets.map(Target::Card);
            choose_targets(&mut g, &selected[..n]);
            pay(&mut g);
            settle(&mut g);
            assert!(g.object_view(id).tapped);
            let amount = i128::from(index) + 1;
            match name {
                "Cabal Torturer" => assert_eq!(stats(&g, targets[0]), (3 - amount, 3 - amount)),
                "Chainflinger" => assert_eq!(g.object_view(targets[0]).damage, amount),
                _ => {
                    for (j, card) in targets.iter().enumerate() {
                        assert_eq!(g.object_view(*card).tapped, land != (j < n));
                    }
                }
            }
        }
    }
}
#[test]
fn graveyard_exile_keeps_all_targets_in_one_graveyard() {
    for name in ["Carrion Beetles", "Rag Dealer"] {
        for who in [P, Q] {
            let mut g = scenario(P);
            let id = ally(&mut g, name);
            let wrong = put(&mut g, who.other(), "Shock", Zone::Graveyard);
            let cards = ["Forest", "Opt", "Bear Cub"].map(|n| put(&mut g, who, n, Zone::Graveyard));
            exact_cost(&mut g, [0, 0, 1, 0, 0, 2], activate(id, 0));
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(cards[0]),
                },
            );
            invalid(&mut g, wrong);
            invalid(&mut g, cards[0]);
            choose_targets(
                &mut g,
                &cards[1..]
                    .iter()
                    .copied()
                    .map(Target::Card)
                    .collect::<Vec<_>>(),
            );
            pay(&mut g);
            settle(&mut g);
            assert!(g.object_view(id).tapped);
            for card in cards {
                assert_eq!(g.object_view(card).zone, Zone::Exile);
            }
            assert_eq!(g.object_view(wrong).zone, Zone::Graveyard);
        }
    }
}
#[test]
fn multiple_targets_check_optional_and_mandatory_bindings() {
    for name in ["Bane's Invoker", "Fire Shrine Keeper", "Razorgrass Invoker"] {
        let mut root = scenario(P);
        let source = ally(&mut root, name);
        let targets = [
            ally(&mut root, "Ancient Brontodon"),
            enemy(&mut root, "Ancient Brontodon"),
        ];
        let damage = name == "Fire Shrine Keeper";
        let also_self = name == "Razorgrass Invoker";
        let max = if also_self { 1 } else { 2 };
        for count in 0..=max {
            let mut g = root.clone();
            let base = stats(&g, source);
            exact_cost(
                &mut g,
                if damage {
                    [0, 0, 0, 1, 0, 7]
                } else {
                    generic(8)
                },
                activate(source, 0),
            );
            if also_self {
                invalid(&mut g, source);
            }
            choose_targets(&mut g, &targets.map(Target::Card)[..count]);
            pay(&mut g);
            settle(&mut g);
            if damage {
                assert_eq!(g.object_view(source).zone, Zone::Graveyard);
            }
            if also_self {
                assert_eq!(stats(&g, source), (base.0 + 3, base.1 + 3));
            }
            for (j, card) in targets.iter().enumerate() {
                let bonus = if j >= count || damage {
                    0
                } else if also_self {
                    3
                } else {
                    2
                };
                assert_eq!(stats(&g, *card), (9 + bonus, 9 + bonus));
                assert_eq!(
                    g.object_view(*card).damage,
                    if j < count && damage { 3 } else { 0 }
                );
                assert_eq!(
                    g.keywords(*card),
                    if bonus == 2 {
                        Keywords::FLYING
                    } else {
                        Keywords::NONE
                    }
                );
            }
        }
    }
    let mut g = scenario(P);
    let source = ally(&mut g, "Nimbleclaw Adept");
    let land = enemy(&mut g, "Forest");
    let creature = ally(&mut g, "Hill Giant");
    for id in [land, creature] {
        g.state.objects[id as usize].tapped = true;
    }
    g.state.step = Step::End;
    reject(&mut g, activate(source, 0));
    g.state.step = Step::Main1;
    act(&mut g, activate(source, 0));
    invalid(&mut g, source);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    reject(&mut g, Action::FinishTargets);
    aim(&mut g, creature);
    pay(&mut g);
    settle(&mut g);
    assert!(!g.object_view(land).tapped && !g.object_view(creature).tapped);
    g.state.objects[source as usize].tapped = false;
    reject(&mut g, activate(source, 0));
}
#[test]
fn counterparts_topdeck_allies_and_strengthen_either_side() {
    for (name, top, power, defense) in [
        ("Civic Guildmage", 1, 0, 1),
        ("Nightscape Apprentice", 0, 0, 0),
        ("Sunscape Apprentice", 1, 1, 1),
    ] {
        for index in [0, 1] {
            let mut g = scenario(P);
            let id = ally(&mut g, name);
            let friend = ally(&mut g, "Bear Cub");
            let foe = enemy(&mut g, "Bear Cub");
            let mana = if index == top {
                U
            } else if defense == 0 {
                R
            } else {
                G
            };
            exact_cost(&mut g, mana, activate(id, index));
            if index == top {
                invalid(&mut g, foe);
            }
            aim(&mut g, if index == top { friend } else { foe });
            pay(&mut g);
            settle(&mut g);
            assert!(g.object_view(id).tapped);
            if index == top {
                assert_eq!(g.state.players[0].library.last(), Some(&friend));
            } else {
                assert_eq!(stats(&g, foe), (2 + power, 2 + defense));
                if defense == 0 {
                    assert_eq!(g.keywords(foe), Keywords::FIRST_STRIKE);
                }
            }
        }
    }
}

#[test]
fn may_tap_or_untap_preserves_the_decline_branch() {
    for (name, payment, target) in [
        ("Stonybrook Angler", [0, 1, 0, 0, 0, 1], "Bear Cub"),
        ("Teardrop Kami", [0; 6], "Hill Giant"),
        ("Trickster Mage", U, "Short Bow"),
        ("Rimewind Taskmage", generic(1), "Glorious Anthem"),
    ] {
        for tapped in [true, false] {
            let mut g = scenario(P);
            let id = ally(&mut g, name);
            let subject = enemy(&mut g, target);
            g.state.objects[subject as usize].tapped = tapped;
            let extra = put(&mut g, P, "Forest", Zone::Hand);
            if name == "Rimewind Taskmage" {
                for _ in 0..3 {
                    ally(&mut g, "Boreal Centaur");
                }
                enemy(&mut g, "Snow-Covered Forest");
                reject(&mut g, activate(id, 0));
                ally(&mut g, "Boreal Centaur");
            }
            exact_cost(&mut g, payment, activate(id, 0));
            aim(&mut g, subject);
            if name == "Trickster Mage" {
                choose_material(&mut g, extra);
            }
            committed(&mut g);
            if name == "Teardrop Kami" {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            } else {
                assert!(g.object_view(id).tapped);
            }
            for _ in 0..2 {
                act(&mut g, Action::Pass);
            }
            for accept in [true, false] {
                let mut child = g.clone();
                apply_raw_and_index(&mut child, Action::ChooseOptional { accept });
                settle(&mut child);
                assert_eq!(child.object_view(subject).tapped, tapped != accept);
            }
        }
    }
}
#[test]
fn tap_and_untap_effects_respect_control_and_timing() {
    let mut g = scenario(P);
    let id = ally(&mut g, "Elvish Hunter");
    let victim = enemy(&mut g, "Bear Cub");
    exact_cost(&mut g, [0, 0, 0, 0, 1, 1], activate(id, 0));
    aim(&mut g, victim);
    pay(&mut g);
    settle(&mut g);
    assert!(!g.object_view(victim).tapped && g.object_view(id).tapped);
    g.state.objects[victim as usize].tapped = true;
    g.state.active = Q;
    for expected in [true, false] {
        g.begin_step(Step::Untap);
        assert!(!g.untap_active_player());
        assert_eq!(g.object_view(victim).tapped, expected);
    }
    let mut g = scenario(P);
    let id = ally(&mut g, "Vedalken Certarch");
    for _ in 0..2 {
        ally(&mut g, "Short Bow");
    }
    let bow = enemy(&mut g, "Short Bow");
    let wrong = enemy(&mut g, "Glorious Anthem");
    reject(&mut g, activate(id, 0));
    ally(&mut g, "Meteor Golem");
    act(&mut g, activate(id, 0));
    invalid(&mut g, wrong);
    aim(&mut g, bow);
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(bow).tapped && g.object_view(id).tapped);
    let minion = ally(&mut g, "Tidewater Minion");
    assert_eq!(g.keywords(minion), Keywords::DEFENDER);
    exact_cost(&mut g, generic(4), activate(minion, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.keywords(minion), Keywords::NONE);
    act(&mut g, activate(minion, 1));
    aim(&mut g, bow);
    pay(&mut g);
    settle(&mut g);
    assert!(!g.object_view(bow).tapped && g.object_view(minion).tapped);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(g.keywords(minion), Keywords::DEFENDER);
}
#[test]
fn paid_restrictions_and_keyword_removal_change_combat() {
    for name in ["Bola Warrior", "Krark-Clan Ogre"] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let attacker = ally(&mut g, "Hill Giant");
        let blocker = enemy(&mut g, "Bear Cub");
        let material = if name == "Bola Warrior" {
            put(&mut g, P, "Opt", Zone::Hand)
        } else {
            ally(&mut g, "Short Bow")
        };
        exact_cost(&mut g, R, activate(id, 0));
        aim(&mut g, blocker);
        choose_material(&mut g, material);
        committed(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(material).zone, Zone::Graveyard);
        assert_eq!(g.object_view(id).tapped, name == "Bola Warrior");
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        reject(&mut g, Action::Block { attacker, blocker });
    }
    let mut g = scenario(P);
    let id = ally(&mut g, "Goblin Skycutter");
    let target = enemy(&mut g, "Air Elemental");
    act(&mut g, activate(id, 0));
    invalid(&mut g, id);
    aim(&mut g, target);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert_eq!(g.object_view(target).damage, 2);
    assert_eq!(g.keywords(target), Keywords::NONE);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(g.keywords(target), Keywords::FLYING);
}
#[test]
fn destroy_only_a_face_down_creature_or_an_aura_on_an_ally() {
    let mut g = scenario(P);
    let id = ally(&mut g, "Miracle Worker");
    let ally = ally(&mut g, "Bear Cub");
    let foe = enemy(&mut g, "Bear Cub");
    let spell = put(&mut g, P, "Pacifism", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(foe)));
    settle(&mut g);
    reject(&mut g, activate(id, 0));
    let aura = put(&mut g, P, "Pacifism", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(ally)));
    settle(&mut g);
    act(&mut g, activate(id, 0));
    invalid(&mut g, spell);
    aim(&mut g, aura);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert!(g.on_battlefield(spell));
    let mut g = scenario(P);
    let id = put(&mut g, P, "Nosy Goblin", Zone::Battlefield);
    let hand = put(&mut g, P, "Culvert Ambusher", Zone::Hand);
    let face = announce_hand_disguise(&mut g, hand).card;
    pay(&mut g);
    settle(&mut g);
    act(&mut g, activate(id, 0));
    invalid(&mut g, id);
    aim(&mut g, face);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert!(!g.on_battlefield(face));
}
#[test]
fn alternate_abilities_choose_between_distinct_outcomes() {
    for index in [0, 1] {
        let mut g = scenario(P);
        let id = ally(&mut g, "Brine Shaman");
        let cost = ally(&mut g, "Bear Cub");
        let card = put(
            &mut g,
            P,
            "Bear Cub",
            if index == 0 {
                Zone::Battlefield
            } else {
                Zone::Hand
            },
        );
        let target = if index == 0 {
            Target::Card(card)
        } else {
            cast(&mut g, card, None);
            Target::Spell(card)
        };
        exact_cost(
            &mut g,
            if index == 0 {
                [0; 6]
            } else {
                [0, 2, 0, 0, 0, 1]
            },
            activate(id, index),
        );
        choose_targets(&mut g, &[target]);
        choose_material(&mut g, cost);
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        settle(&mut g);
        assert_eq!(g.object_view(id).tapped, index == 0);
        assert_eq!(g.object_view(cost).zone, Zone::Graveyard);
        if index == 0 {
            assert_eq!(stats(&g, card), (4, 4));
        } else {
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        }
    }
    let mut g = scenario(P);
    let id = ally(&mut g, "Sarcomite Myr");
    let top = put(&mut g, P, "Opt", Zone::Library);
    for index in [0, 1] {
        exact_cost(&mut g, generic(2), activate(id, index));
        pay(&mut g);
        settle(&mut g);
        if index == 0 {
            assert_eq!(g.keywords(id), Keywords::FLYING);
        }
    }
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    let mut g = scenario(P);
    let id = ally(&mut g, "Urborg Mindsucker");
    let hand = ["Island", "Shock"].map(|n| put(&mut g, Q, n, Zone::Hand));
    g.state.step = Step::End;
    reject(&mut g, activate(id, 0));
    g.state.step = Step::Main1;
    exact_cost(&mut g, [0, 0, 1, 0, 0, 0], activate(id, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    choose_targets(&mut g, &[Target::Player(Q)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert_eq!(
        hand.iter()
            .filter(|&&id| g.object_view(id).zone == Zone::Graveyard)
            .count(),
        1
    );
}
#[test]
fn both_players_can_activate_the_boost_or_ability_loss() {
    for (name, cost, index, keyword, bonus) in [
        ("Flailing Soldier", 1, 0, Keywords::NONE, 1),
        ("Flailing Soldier", 1, 1, Keywords::NONE, -1),
        ("Ribbon Snake", 2, 0, Keywords::FLYING, 0),
        ("Vintara Elephant", 3, 0, Keywords::TRAMPLE, 0),
        ("Zerapa Minotaur", 2, 0, Keywords::FIRST_STRIKE, 0),
    ] {
        for owner in [P, Q] {
            let mut g = scenario(P);
            let id = put(&mut g, owner, name, Zone::Battlefield);
            let base = stats(&g, id);
            assert_eq!(g.keywords(id), keyword);
            exact_cost(&mut g, generic(cost), activate(id, index));
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.state.players[0].mana, [0; 6]);
            assert_eq!(stats(&g, id), (base.0 + bonus, base.1 + bonus));
            assert_eq!(g.keywords(id), Keywords::NONE);
            g.begin_step(Step::Cleanup);
            g.finish_cleanup();
            assert_eq!(stats(&g, id), base);
            assert_eq!(g.keywords(id), keyword);
        }
    }
}
