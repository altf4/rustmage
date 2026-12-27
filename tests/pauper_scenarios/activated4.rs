//! Creature mana sources, chosen colors, and library searches.
use crate::flows::{apply_raw_and_index, choose_targets};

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
const B: Mana = [0, 0, 1, 0, 0, 0];
const R: Mana = [0, 0, 0, 1, 0, 0];
const G: Mana = [0, 0, 0, 0, 1, 0];
const C: Mana = [0, 0, 0, 0, 0, 1];
const NONE: Mana = [0; 6];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    Tap,
    Sacrifice,
    Repeat,
    Once,
}
fn make(card: CardId, ability: u16, production: Mana, payment: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        production,
        payment,
        counter_payment: Counters::default(),
    }
}
#[track_caller]
fn produce(
    name: &str,
    ability: u16,
    payment: Mana,
    outputs: &[Mana],
    manner: Use,
    loss: i128,
    printed: Keywords,
) {
    let mut g = scenario(P);
    let card = put(&mut g, P, name, Zone::Battlefield);
    g.state.players[0].mana = payment;
    assert_eq!(g.keywords(card), printed, "{name}");
    for wrong in [W, U, B, R, G, C] {
        if !outputs.contains(&wrong) {
            reject(&mut g, make(card, ability, wrong, payment));
        }
    }
    for &color in outputs {
        let mut child = g.clone();
        let action = make(card, ability, color, payment);
        child.state.objects[card as usize].summoning_sick = true;
        if manner == Use::Tap || name == "Basal Thrull" {
            reject(&mut child, action.clone());
            child.state.objects[card as usize].summoning_sick = false;
        }
        apply_raw_and_index(&mut child, action.clone());
        assert_eq!(child.state.players[0].mana, color, "{name}");
        assert_eq!(child.state.players[0].life, 20 - loss);
        assert!(child.state.stack.is_empty());
        match manner {
            Use::Tap => assert!(child.object_view(card).tapped),
            Use::Sacrifice => assert_eq!(child.object_view(card).zone, Zone::Graveyard),
            Use::Repeat | Use::Once => {
                assert!(!child.object_view(card).tapped);
                child.state.players[0].mana = payment;
                assert_eq!(
                    child.legal_actions().contains(&action),
                    manner == Use::Repeat,
                    "{name}"
                );
            }
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Resource {
    Card,
    Artifact,
    Forest,
    Value,
}
#[track_caller]
fn convert(name: &str, payment: Mana, expected: Mana, resource: Resource) {
    let mut g = scenario(P);
    let card = put(&mut g, P, name, Zone::Battlefield);
    let (material, zone) = match resource {
        Resource::Forest => ("Forest", Zone::Battlefield),
        Resource::Card => ("Opt", Zone::Hand),
        Resource::Artifact | Resource::Value => ("Meteor Golem", Zone::Battlefield),
    };
    let good = put(&mut g, P, material, zone);
    let invalid = put(&mut g, Q, material, zone);
    g.state.players[0].mana = payment;
    let mut outputs = vec![expected];
    if resource == Resource::Forest {
        outputs.extend([[0, 0, 0, 2, 1, 0], [0, 0, 0, 1, 2, 0], [0, 0, 0, 0, 3, 0]]);
    }
    for amount in outputs {
        let mut child = g.clone();
        let action = Action::AnnounceMana {
            card,
            ability: 0,
            counter_payment: Counters::default(),
            production: if resource == Resource::Value {
                NONE
            } else {
                amount
            },
        };
        apply_raw_and_index(&mut child, action);
        let object = g.object_ref(invalid);
        reject(&mut child, Action::ChooseAdditionalCost { object });
        let object = g.object_ref(good);
        apply_raw_and_index(&mut child, Action::ChooseAdditionalCost { object });
        if matches!(child.state.pending, Pending::PayCosts { .. }) {
            pay(&mut child);
        }
        assert!(child.state.stack.is_empty());
        assert_eq!(child.state.players[0].mana, amount, "{name}");
        assert_eq!(child.object_view(good).zone, Zone::Graveyard);
        if name == "Overeager Apprentice" {
            assert_eq!(child.object_view(card).zone, Zone::Graveyard);
        } else {
            assert_eq!(child.object_view(card).tapped, name != "Skirge Familiar");
        }
    }
}

#[test]
fn mana_amounts_and_colors_follow_the_live_battlefield() {
    for (name, support, quantity) in [
        ("Overgrown Battlement", "Wall of Wood", 2),
        ("Priest of Titania", "Llanowar Elves", 3),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        put(&mut g, P, support, Zone::Battlefield);
        put(&mut g, Q, support, Zone::Battlefield);
        put(&mut g, P, "Bear Cub", Zone::Battlefield);
        g.state.players[0].mana = NONE;
        reject(&mut g, make(card, 0, G, NONE));
        let green = [0, 0, 0, 0, quantity, 0];
        apply_raw_and_index(&mut g, make(card, 0, green, NONE));
        assert_eq!(g.state.players[0].mana, green);
    }
    let mut g = scenario(P);
    let card = put(&mut g, P, "Naga Vitalist", Zone::Battlefield);
    put(&mut g, P, "Forest", Zone::Battlefield);
    put(&mut g, P, "Wastes", Zone::Battlefield);
    put(&mut g, Q, "Mountain", Zone::Battlefield);
    g.state.players[0].mana = NONE;
    reject(&mut g, make(card, 0, R, NONE));
    for production in [C, G] {
        let mut child = g.clone();
        apply_raw_and_index(&mut child, make(card, 0, production, NONE));
        assert_eq!(child.state.players[0].mana, production);
    }
    let mut g = scenario(P);
    let card = put(&mut g, P, "Viridian Joiner", Zone::Battlefield);
    g.state.objects[card as usize].counters.plus_one = 2;
    g.state.players[0].mana = NONE;
    let green = [0, 0, 0, 0, 3, 0];
    apply_raw_and_index(&mut g, make(card, 0, green, NONE));
    assert_eq!(g.state.players[0].mana, green);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Whisperer of the Wilds", Zone::Battlefield);
    put(&mut g, Q, "Air Elemental", Zone::Battlefield);
    g.state.players[0].mana = NONE;
    let double = [0, 0, 0, 0, 2, 0];
    reject(&mut g, make(card, 1, double, NONE));
    let mut single = g.clone();
    act(&mut single, make(card, 0, G, NONE));
    assert_eq!(single.state.players[0].mana, G);
    put(&mut g, P, "Air Elemental", Zone::Battlefield);
    apply_raw_and_index(&mut g, make(card, 1, double, NONE));
    assert_eq!(g.state.players[0].mana, double);
}

#[test]
fn elves_make_only_their_chosen_color_and_any_fixed_color() {
    for name in ["Quirion Elves", "Silhana Starfletcher"] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, card, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        for (color, production) in [
            (ChoiceColor::White, W),
            (ChoiceColor::Blue, U),
            (ChoiceColor::Black, B),
            (ChoiceColor::Red, R),
            (ChoiceColor::Green, G),
        ] {
            let mut child = g.clone();
            let value = EntryChoiceValue::Color(color);
            apply_raw_and_index(&mut child, Action::ChooseEntryValue { value });
            settle(&mut child);
            assert_eq!(child.object_view(card).entry_choice, Some(value));
            child.state.objects[card as usize].summoning_sick = false;
            child.state.players[0].mana = NONE;
            let index = if name == "Quirion Elves" {
                let mut fixed = child.clone();
                act(&mut fixed, make(card, 0, G, NONE));
                assert_eq!(fixed.state.players[0].mana, G);
                1
            } else {
                assert!(child.keywords(card).contains(Keywords::REACH));
                0
            };
            for wrong in [W, U, B, R, G, C] {
                if wrong != production {
                    reject(&mut child, make(card, index, wrong, NONE));
                }
            }
            act(&mut child, make(card, index, production, NONE));
            assert_eq!(child.state.players[0].mana, production);
        }
    }
}

#[test]
fn mana_sources_offer_their_distinct_stack_abilities() {
    for (name, index, payment) in [
        ("Ceta Disciple", 0, R),
        ("Heart Warden", 1, [0, 0, 0, 0, 0, 2]),
        ("Wose Pathfinder", 1, [0, 0, 0, 0, 1, 6]),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        let creature = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        g.state.players[0].mana = payment;
        act(&mut g, activate(card, index));
        if name != "Heart Warden" {
            if name == "Wose Pathfinder" {
                reject(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(card),
                    },
                );
            }
            choose_targets(&mut g, &[Target::Card(creature)]);
        }
        pay(&mut g);
        settle(&mut g);
        match name {
            "Heart Warden" => {
                assert_eq!(g.object_view(card).zone, Zone::Graveyard);
                assert_eq!(g.hand_count(P), 1);
            }
            "Wose Pathfinder" => {
                assert_eq!(stats(&g, creature), (5, 5));
                assert!(g.keywords(creature).contains(Keywords::TRAMPLE));
            }
            _ => assert_eq!(stats(&g, creature), (4, 2)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Search {
    RebelThree,
    RebelTwo,
    MercTwo,
    MercOne,
    Basic,
    BasicPair,
    BasicHand,
    Forests,
    Named,
}
#[track_caller]
fn recruit(name: &str, mana: Mana, search: Search, printed: Keywords) {
    let mut g = scenario(P);
    let source = put(
        &mut g,
        P,
        name,
        if search == Search::Named {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        },
    );
    assert_eq!(g.keywords(source), printed, "{name}");
    let (eligible, excess) = match search {
        Search::RebelThree => ("Leonin Lightbringer", "Wartime Protestors"),
        Search::RebelTwo => ("Steadfast Guard", "Leonin Lightbringer"),
        Search::MercTwo => ("Misshapen Fiend", "Cactusfolk Sureshot"),
        Search::MercOne => ("Hired Claw", "Misshapen Fiend"),
        Search::Basic | Search::BasicHand | Search::BasicPair => ("Plains", "Jetmir's Garden"),
        Search::Forests => ("Jetmir's Garden", "Plains"),
        Search::Named => ("Trustworthy Scout", "Bear Cub"),
    };
    let first = put(&mut g, P, eligible, Zone::Library);
    let second = put(&mut g, P, "Forest", Zone::Library);
    let wrong = put(&mut g, P, excess, Zone::Library);
    let foreign = put(&mut g, Q, eligible, Zone::Library);
    let cost = match name {
        "Bog Glider" => Some((
            put(&mut g, P, "Mountain", Zone::Battlefield),
            Zone::Graveyard,
        )),
        "Greenseeker" => Some((put(&mut g, P, "Mountain", Zone::Hand), Zone::Graveyard)),
        "Everbark Shaman" => Some((
            put(&mut g, P, "Yavimaya Sojourner", Zone::Graveyard),
            Zone::Exile,
        )),
        _ => None,
    };
    let index = u16::from(name == "Blightspeaker");
    if index == 1 {
        let mut child = g.clone();
        act(&mut child, activate(source, 0));
        choose_targets(&mut child, &[Target::Player(Q)]);
        pay(&mut child);
        settle(&mut child);
        assert_eq!(child.state.players[1].life, 19);
    }
    exact_cost(&mut g, mana, activate(source, index));
    if let Some((id, _)) = cost {
        let object = g.object_ref(id);
        apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.state.players[0].mana, NONE);
    if let Some((id, zone)) = cost {
        assert_eq!(g.object_view(id).zone, zone);
    }
    match search {
        Search::Basic | Search::BasicPair => {
            assert_eq!(g.object_view(source).zone, Zone::Graveyard)
        }
        Search::Named => assert_eq!(g.object_view(source).zone, Zone::Exile),
        _ => assert!(g.object_view(source).tapped),
    }
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(g.observe(P).search_choice.is_some());
    assert!(g.observe(Q).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: wrong });
    reject(&mut g, Action::ChooseSearch { card: foreign });
    let mut miss = g.clone();
    act(&mut miss, Action::FinishSearch);
    assert_eq!(miss.object_view(first).zone, Zone::Library);
    apply_raw_and_index(&mut g, Action::ChooseSearch { card: first });
    let pair = matches!(search, Search::BasicPair | Search::Forests);
    if pair {
        act(&mut g, Action::ChooseSearch { card: second });
    }
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    for id in [first, second].into_iter().take(1 + usize::from(pair)) {
        if matches!(
            search,
            Search::Named | Search::BasicHand | Search::BasicPair
        ) {
            assert_eq!(g.object_view(id).zone, Zone::Hand);
            assert!(g.observe(Q).known_hand.contains(&g.object_ref(id)));
        } else {
            assert!(g.on_battlefield(id));
            assert_eq!(
                g.object_view(id).tapped,
                matches!(search, Search::Forests | Search::Basic)
            );
        }
    }
}

#[test]
fn mana_abilities_charge_the_printed_cost_and_offer_exact_outputs() {
    produce(
        "Elves of Deep Shadow",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 1, 0, 0, 0]],
        Use::Tap,
        1,
        Keywords::NONE,
    );
    produce(
        "Agent of Stromgald",
        0,
        [0, 0, 0, 1, 0, 0],
        &[[0, 0, 1, 0, 0, 0]],
        Use::Repeat,
        0,
        Keywords::NONE,
    );
    produce(
        "Apprentice Wizard",
        0,
        [0, 1, 0, 0, 0, 0],
        &[[0, 0, 0, 0, 0, 3]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Avacyn's Pilgrim",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[1, 0, 0, 0, 0, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Basal Thrull",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 2, 0, 0, 0]],
        Use::Sacrifice,
        0,
        Keywords::NONE,
    );
    produce(
        "Blightsoil Druid",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 0, 0, 1, 0]],
        Use::Tap,
        1,
        Keywords::NONE,
    );
    produce(
        "Blood Celebrant",
        0,
        [0, 0, 1, 0, 0, 0],
        &[
            [1, 0, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 0, 0, 1, 0],
        ],
        Use::Repeat,
        1,
        Keywords::NONE,
    );
    produce(
        "Blood Pet",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 1, 0, 0, 0]],
        Use::Sacrifice,
        0,
        Keywords::NONE,
    );
    produce(
        "Blood Vassal",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 2, 0, 0, 0]],
        Use::Sacrifice,
        0,
        Keywords::NONE,
    );
    produce(
        "Bog Initiate",
        0,
        [0, 0, 0, 0, 0, 1],
        &[[0, 0, 1, 0, 0, 0]],
        Use::Repeat,
        0,
        Keywords::NONE,
    );
    produce(
        "Ceta Disciple",
        1,
        [0, 0, 0, 0, 1, 0],
        &[
            [1, 0, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 0, 0, 1, 0],
        ],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Coal Golem",
        0,
        [0, 0, 0, 0, 0, 3],
        &[[0, 0, 0, 3, 0, 0]],
        Use::Sacrifice,
        0,
        Keywords::NONE,
    );
    produce(
        "Druid of the Anima",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 0, 1, 0, 0], [0, 0, 0, 0, 1, 0], [1, 0, 0, 0, 0, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Fire Sprites",
        0,
        [0, 0, 0, 0, 1, 0],
        &[[0, 0, 0, 1, 0, 0]],
        Use::Tap,
        0,
        Keywords::FLYING,
    );
    produce(
        "Gold Myr",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[1, 0, 0, 0, 0, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Heart Warden",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 0, 0, 1, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Helionaut",
        0,
        [0, 0, 0, 0, 0, 1],
        &[
            [1, 0, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 0, 0, 1, 0],
        ],
        Use::Tap,
        0,
        Keywords::FLYING,
    );
    produce(
        "Iron Myr",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 0, 1, 0, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Leaden Myr",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 1, 0, 0, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Llanowar Dead",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 1, 0, 0, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Morgue Toad",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 1, 0, 1, 0, 0]],
        Use::Sacrifice,
        0,
        Keywords::NONE,
    );
    produce(
        "Nightshade Dryad",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 0, 0, 0, 1]],
        Use::Tap,
        0,
        Keywords::DEATHTOUCH,
    );
    produce(
        "Nightshade Dryad",
        1,
        [0, 0, 0, 0, 0, 0],
        &[
            [1, 0, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 0, 0, 1, 0],
        ],
        Use::Tap,
        0,
        Keywords::DEATHTOUCH,
    );
    produce(
        "Ornithopter of Paradise",
        0,
        [0, 0, 0, 0, 0, 0],
        &[
            [1, 0, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 0, 0, 1, 0],
        ],
        Use::Tap,
        0,
        Keywords::FLYING,
    );
    produce(
        "Orochi Leafcaller",
        0,
        [0, 0, 0, 0, 1, 0],
        &[
            [1, 0, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 0, 0, 1, 0],
        ],
        Use::Repeat,
        0,
        Keywords::NONE,
    );
    produce(
        "Satyr Hedonist",
        0,
        [0, 0, 0, 1, 0, 0],
        &[[0, 0, 0, 3, 0, 0]],
        Use::Sacrifice,
        0,
        Keywords::NONE,
    );
    produce(
        "Sea Scryer",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 0, 0, 0, 1]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Sea Scryer",
        1,
        [0, 0, 0, 0, 0, 1],
        &[[0, 1, 0, 0, 0, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Shire Scarecrow",
        0,
        [0, 0, 0, 0, 0, 1],
        &[
            [1, 0, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 0, 0, 1, 0],
        ],
        Use::Once,
        0,
        Keywords::DEFENDER,
    );
    produce(
        "Silver Myr",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 1, 0, 0, 0, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Sisters of the Flame",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 0, 1, 0, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Skyshroud Elf",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 0, 0, 1, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Skyshroud Elf",
        1,
        [0, 0, 0, 0, 0, 1],
        &[[0, 0, 0, 1, 0, 0], [1, 0, 0, 0, 0, 0]],
        Use::Repeat,
        0,
        Keywords::NONE,
    );
    produce(
        "Steward of Valeron",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 0, 0, 1, 0]],
        Use::Tap,
        0,
        Keywords::VIGILANCE,
    );
    produce(
        "Urborg Elf",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 1, 0, 0, 0], [0, 0, 0, 0, 1, 0], [0, 1, 0, 0, 0, 0]],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Vesper Ghoul",
        0,
        [0, 0, 0, 0, 0, 0],
        &[
            [1, 0, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 0, 0, 1, 0],
        ],
        Use::Tap,
        1,
        Keywords::NONE,
    );
    produce(
        "Vine Trellis",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 0, 0, 1, 0]],
        Use::Tap,
        0,
        Keywords::DEFENDER,
    );
    produce(
        "Viridian Acolyte",
        0,
        [0, 0, 0, 0, 0, 1],
        &[
            [1, 0, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 0, 0, 1, 0],
        ],
        Use::Tap,
        0,
        Keywords::NONE,
    );
    produce(
        "Warden of Geometries",
        0,
        [0, 0, 0, 0, 0, 0],
        &[[0, 0, 0, 0, 0, 1]],
        Use::Tap,
        0,
        Keywords::VIGILANCE,
    );
    produce(
        "Wose Pathfinder",
        0,
        [0, 0, 0, 0, 0, 0],
        &[
            [1, 0, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 0, 0, 1, 0],
        ],
        Use::Tap,
        0,
        Keywords::NONE,
    );
}

#[test]
fn mana_from_discarded_or_sacrificed_materials_uses_a_real_payment() {
    convert(
        "Bog Witch",
        [0, 0, 1, 0, 0, 0],
        [0, 0, 3, 0, 0, 0],
        Resource::Card,
    );
    convert(
        "Krark-Clan Stoker",
        [0, 0, 0, 0, 0, 0],
        [0, 0, 0, 2, 0, 0],
        Resource::Artifact,
    );
    convert(
        "Orcish Lumberjack",
        [0, 0, 0, 0, 0, 0],
        [0, 0, 0, 3, 0, 0],
        Resource::Forest,
    );
    convert(
        "Overeager Apprentice",
        [0, 0, 0, 0, 0, 0],
        [0, 0, 3, 0, 0, 0],
        Resource::Card,
    );
    convert(
        "Priest of Yawgmoth",
        [0, 0, 0, 0, 0, 0],
        [0, 0, 7, 0, 0, 0],
        Resource::Value,
    );
    convert(
        "Skirge Familiar",
        [0, 0, 0, 0, 0, 0],
        [0, 0, 1, 0, 0, 0],
        Resource::Card,
    );
}

#[test]
fn recruiters_and_scouts_restrict_private_searches_and_destinations() {
    recruit(
        "Amrou Scout",
        [0, 0, 0, 0, 0, 4],
        Search::RebelThree,
        Keywords::NONE,
    );
    recruit(
        "Blightspeaker",
        [0, 0, 0, 0, 0, 4],
        Search::RebelThree,
        Keywords::NONE,
    );
    recruit(
        "Bog Glider",
        [0, 0, 0, 0, 0, 0],
        Search::MercTwo,
        Keywords::FLYING,
    );
    recruit(
        "Cateran Brute",
        [0, 0, 0, 0, 0, 2],
        Search::MercTwo,
        Keywords::NONE,
    );
    recruit(
        "Cateran Persuader",
        [0, 0, 0, 0, 0, 1],
        Search::MercOne,
        Keywords::NONE,
    );
    recruit(
        "Dawntreader Elk",
        [0, 0, 0, 0, 1, 0],
        Search::Basic,
        Keywords::NONE,
    );
    recruit(
        "Defiant Falcon",
        [0, 0, 0, 0, 0, 4],
        Search::RebelThree,
        Keywords::FLYING,
    );
    recruit(
        "Embodiment of Spring",
        [0, 0, 0, 0, 1, 1],
        Search::Basic,
        Keywords::NONE,
    );
    recruit(
        "Everbark Shaman",
        [0, 0, 0, 0, 0, 0],
        Search::Forests,
        Keywords::NONE,
    );
    recruit(
        "Greenseeker",
        [0, 0, 0, 0, 1, 0],
        Search::BasicHand,
        Keywords::NONE,
    );
    recruit(
        "Oashra Cultivator",
        [0, 0, 0, 0, 1, 2],
        Search::Basic,
        Keywords::NONE,
    );
    recruit(
        "Ramosian Lieutenant",
        [0, 0, 0, 0, 0, 4],
        Search::RebelThree,
        Keywords::NONE,
    );
    recruit(
        "Ramosian Sergeant",
        [0, 0, 0, 0, 0, 3],
        Search::RebelTwo,
        Keywords::NONE,
    );
    recruit(
        "Sakura-Tribe Elder",
        [0, 0, 0, 0, 0, 0],
        Search::Basic,
        Keywords::NONE,
    );
    recruit(
        "Silkwing Scout",
        [0, 0, 0, 0, 1, 0],
        Search::Basic,
        Keywords::FLYING,
    );
    recruit(
        "Trustworthy Scout",
        [1, 0, 0, 0, 0, 1],
        Search::Named,
        Keywords::NONE,
    );
    recruit(
        "Wild-Field Scarecrow",
        [0, 0, 0, 0, 0, 2],
        Search::BasicPair,
        Keywords::DEFENDER,
    );
}
