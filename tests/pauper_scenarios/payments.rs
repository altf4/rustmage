//! Paid casts and mana abilities for the Pauper additions.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[path = "../support/iko.rs"]
mod branches;
use branches::{aim, branch};

const P: Player = Player::P0;
const C: Mana = [0, 0, 0, 0, 0, 1];
const G: Mana = [0, 0, 0, 0, 1, 0];

#[test]
fn hybrid_splits_preserve_fixed_symbols_and_targets() {
    // Mana indices follow WUBRG.
    for (name, generic, count, first, second) in [
        ("Nature's Chant", 1, 1, 4, 0),
        ("Unmake", 0, 3, 0, 2),
        ("Boros Recruit", 0, 1, 3, 0),
        ("Golgari Longlegs", 3, 2, 2, 4),
        ("Hobgoblin Dragoon", 2, 1, 3, 0),
        ("Loamdragger Giant", 4, 3, 3, 4),
        ("Merfolk of the Depths", 4, 2, 4, 1),
        ("Nip Gwyllion", 0, 1, 0, 2),
        ("Old Ghastbark", 3, 2, 4, 0),
        ("Rakdos Shred-Freak", 0, 2, 2, 3),
        ("Sewn-Eye Drake", 2, 1, 1, 3),
        ("Slippery Bogle", 0, 1, 4, 1),
        ("Vassal Soul", 1, 2, 0, 1),
        ("Zealous Guardian", 0, 1, 0, 1),
    ] {
        let mut base = scenario(P);
        let card = put(&mut base, P, name, Zone::Hand);
        let target = matches!(name, "Nature's Chant" | "Unmake")
            .then(|| put(&mut base, P.other(), "Manakin", Zone::Battlefield));
        base.state.players[0].mana = [0, 0, 0, 0, 0, 8];
        reject(&mut base, Action::AnnounceCast { card });
        for n in 0..=count {
            let mut g = base.clone();
            let mut colored = [0; 6];
            colored[first] = n;
            colored[second] = count - n;
            if name == "Sewn-Eye Drake" {
                colored[2] = 1;
            }
            let mut payment = colored;
            payment[5] = generic;
            g.state.players[0].mana = payment;
            act(&mut g, Action::AnnounceCast { card });
            let choices = g.observe(P).cost_choices;
            assert_eq!(choices.len(), 1, "{name} {payment:?}");
            assert_eq!(choices[0].cost, ManaCost { colored, generic }, "{name}");
            branch(
                &mut g,
                Action::ChooseSpellCost {
                    cost: choices[0].index,
                },
            );
            if let Some(id) = target {
                aim(&mut g, Target::Card(id));
            }
            act(&mut g, Action::PayCosts { payment });
            assert_eq!(g.state.players[0].mana, [0; 6]);
            settle(&mut g);
            if let Some(id) = target {
                let zone = if name == "Unmake" {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                };
                assert_eq!(g.object_view(id).zone, zone);
            } else {
                assert!(g.on_battlefield(card), "{name}");
            }
        }
    }
}

#[test]
fn phyrexian_mana_can_be_paid_in_life_without_changing_mana_value() {
    for (name, generic, color, symbols) in [
        ("Porcelain Legionnaire", 2, 0, 1),
        ("Spined Thopter", 2, 1, 1),
        ("Vault Skirge", 1, 2, 1),
        ("Slash Panther", 4, 3, 1),
        ("Thundering Tanadon", 4, 4, 2),
    ] {
        let mut base = scenario(P);
        let card = put(&mut base, P, name, Zone::Hand);
        let mut payment = [0, 0, 0, 0, 0, generic];
        payment[color] = symbols;
        base.state.players[0].mana = payment;
        act(&mut base, Action::AnnounceCast { card });
        assert!(base.observe(P.other()).cost_choices.is_empty());
        let choices = base.observe(P).cost_choices;
        assert_eq!(choices.len(), symbols as usize + 1, "{name}");
        for paid in 0..=symbols {
            let mut g = base.clone();
            let life = 2 * (symbols - paid);
            let route = choices
                .iter()
                .find(|c| c.phyrexian_life.unwrap_or(0) == life)
                .unwrap();
            branch(&mut g, Action::ChooseSpellCost { cost: route.index });
            if life > 0 {
                act(&mut g, Action::BeginOrderedCosts);
                for kind in [CastCostClause::Life(life), CastCostClause::Mana] {
                    let costs = g.observe(P).cast_costs.unwrap();
                    let clause = costs
                        .clauses
                        .iter()
                        .position(|c| c.clause == kind && !c.paid)
                        .unwrap() as u16;
                    act(&mut g, Action::ChooseCastCost { clause });
                }
            }
            payment[color] = paid;
            branch(&mut g, Action::PayCosts { payment });
            assert_eq!(g.state.players[0].life, 20 - i128::from(life));
            assert_eq!(
                g.state.stack.last().unwrap().mana_value(),
                u64::from(symbols + generic)
            );
            settle(&mut g);
            assert!(g.on_battlefield(card));
        }
    }
}

#[test]
fn nonhybrid_spells_have_only_their_printed_payment() {
    for (name, payment) in [
        ("Elvish Visionary", [0, 0, 0, 0, 1, 1]),
        ("Merchant of Secrets", [0, 1, 0, 0, 0, 2]),
        ("Game-Trail Changeling", [0, 0, 0, 0, 2, 3]),
        ("Patron of the Arts", [0, 0, 0, 1, 0, 2]),
        ("Steelclad Serpent", [0, 1, 0, 0, 0, 5]),
        ("Supply Runners", [1, 0, 0, 0, 0, 4]),
        ("Markov Patrician", [0, 0, 1, 0, 0, 2]),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        assert_eq!(
            Card::from_name(name).unwrap().cost_options().count(),
            1,
            "{name}"
        );
        g.state.players[0].mana = payment;
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::PayCosts { payment });
        assert_eq!(g.object_view(card).zone, Zone::Stack);
    }
}

#[test]
fn creature_sources_obey_summoning_sickness_and_only_boreal_druid_pays_snow() {
    for name in ["Boreal Druid", "Hedron Crawler", "Manakin"] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        assert_eq!(Card::from_name(name).unwrap().info().deck_limit, Some(4));
        cast(&mut g, card, None);
        settle(&mut g);
        g.state.players[0].mana = [0; 6];
        let tap = Action::ActivateMana {
            card,
            ability: 0,
            production: C,
            payment: [0; 6],
            counter_payment: Counters::default(),
        };
        reject(&mut g, tap.clone());
        g.state.objects[card as usize].summoning_sick = false;
        branch(&mut g, tap);
        assert_eq!(g.state.players[0].mana, C);
        let spell = put(&mut g, P, "Honed Khopesh", Zone::Hand);
        cast(&mut g, spell, None);
        let event = g.state.stack.last().unwrap().actual_cast_event().unwrap();
        assert_eq!(event.snow_mana_spent, u64::from(name == "Boreal Druid"));
    }
}

#[test]
fn green_mana_sources_tap_once_and_artifact_land_can_pay_immediately() {
    for name in [
        "Tree of Tales",
        "Copper Myr",
        "Fyndhorn Elves",
        "Elvish Mystic",
        "Leaf Gilder",
        "Golden Hind",
        "Orochi Sustainer",
        "Skyshroud Troopers",
        "Wirewood Elf",
    ] {
        let mut g = scenario(P);
        let card = if name == "Tree of Tales" {
            let land = put(&mut g, P, name, Zone::Hand);
            branch(&mut g, Action::PlayLand { card: land });
            land
        } else {
            put(&mut g, P, name, Zone::Battlefield)
        };
        g.state.players[0].mana = [0; 6];
        let tap = g.legal_actions().into_iter().find(|a| matches!(a,
            Action::TapMana { card: id } | Action::ActivateMana { card: id, .. } if *id == card
        )).unwrap_or_else(|| panic!("missing mana ability for {name}"));
        branch(&mut g, tap.clone());
        assert_eq!(g.state.players[0].mana, G, "{name}");
        assert!(g.object_view(card).tapped);
        reject(&mut g, tap);
    }
}

#[test]
fn loam_dryad_needs_a_second_creature_but_that_creature_can_be_summoning_sick() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Loam Dryad", Zone::Battlefield);
    let enemy = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    g.state.players[0].mana = [0; 6];
    let production = [0, 1, 0, 0, 0, 0];
    let announce = Action::AnnounceMana {
        card,
        ability: 0,
        production,
        counter_payment: Counters::default(),
    };
    reject(&mut g, announce.clone());
    let helper = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state.objects[helper as usize].summoning_sick = true;
    branch(&mut g, announce);
    for id in [card, enemy] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(helper);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert!(g.state.stack.is_empty());
    assert!(g.object_view(card).tapped && g.object_view(helper).tapped);
    assert_eq!(g.state.players[0].mana, production);
}
