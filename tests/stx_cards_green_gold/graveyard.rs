use super::*;
use crate::support::{put, reject, scenario, stats};

fn pay_with(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    for _ in 0..8 {
        if g.state.announcing.is_none() {
            return;
        }
        match g.state.pending {
            Pending::PayCosts { .. } => pay(g),
            Pending::CastCosts { .. } => {
                let costs = g.observe(g.actor().unwrap()).cast_costs.unwrap();
                let clause = costs.clauses.iter().position(|row| !row.paid).unwrap() as u16;
                act(g, Action::ChooseCastCost { clause });
            }
            Pending::AdditionalCost { .. } => checked(g, Action::ChooseAdditionalCost { object }),
            _ => panic!("unexpected payment {:?}", g.state.pending),
        }
    }
    panic!("unpaid sacrifice");
}
fn choose_target(g: &mut Game, id: CardId) {
    reach(g, |g| matches!(g.state.pending, Pending::Targets { .. }));
    checked(
        g,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}

#[test]
fn an_enlarged_sacrifice_pays_once_and_its_last_power_counts_for_both_spell_and_ability() {
    let p = Player::P1;
    let mut g = scenario(p);
    let dina = put(&mut g, p, "Dina, Soul Steeper", Zone::Battlefield);
    let material = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let grow = put(&mut g, p, "Giant Growth", Zone::Hand);
    begin_cast(&mut g, grow, None, None, &[Target::Card(material)]);
    finish(&mut g);
    let spell = put(&mut g, p, "Tend the Pests", Zone::Hand);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let mut removal = g.clone();
    act(&mut removal, Action::AnnounceCast { card: spell });
    pay_with(&mut removal, material);
    assert_eq!(removal.object_view(material).zone, Zone::Graveyard);
    let neg = put(&mut removal, p.other(), "Negate", Zone::Hand);
    priority(&mut removal, p.other());
    begin_cast(&mut removal, neg, None, None, &[Target::Spell(spell)]);
    finish(&mut removal);
    assert!(factory(&removal, p, 8985).is_empty());
    let mut gain = g.clone();
    act(&mut gain, Action::AnnounceCast { card: spell });
    pay_with(&mut gain, material);
    finish(&mut gain);
    let pests = factory(&gain, p, 8985);
    assert_eq!(pests.len(), 5);
    assert!(pests.iter().all(|c| (c.power, c.toughness) == (1, 1)));
    let kill = put(&mut gain, p, "Murder", Zone::Hand);
    begin_cast(&mut gain, kill, None, None, &[Target::Card(pests[0].id)]);
    finish(&mut gain);
    assert_eq!(
        (
            gain.state.players[p.index()].life,
            gain.state.players[p.other().index()].life
        ),
        (21, 19)
    );
    let life = put(&mut gain, p, "Vampire Spawn", Zone::Hand);
    begin_cast(&mut gain, life, None, None, &[]);
    finish(&mut gain);
    assert_eq!(
        (
            gain.state.players[p.index()].life,
            gain.state.players[p.other().index()].life
        ),
        (23, 16)
    );
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, ability(dina, 0));
    g.state.players[p.index()].mana[5] = 1;
    act(&mut g, ability(dina, 0));
    for id in [dina, enemy] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    pay_with(&mut g, material);
    finish(&mut g);
    assert_eq!(stats(&g, dina), (6, 3));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    next_main(&mut g);
    assert_eq!(stats(&g, dina), (1, 3));
}

#[test]
fn exchanging_three_graveyard_cards_produces_one_spirit_and_one_private_scry() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Quintorius, Field Historian", Zone::Battlefield);
    let mentor = put(&mut g, p, "Stonebound Mentor", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Stonebound Mentor", Zone::Battlefield);
    assert_eq!(stats(&g, mentor), (4, 3));
    assert_eq!(stats(&g, other), (3, 3));
    let old = put(&mut g, p, "Island", Zone::Hand);
    let yard = ["Shock", "Hill Giant", "Swamp"].map(|n| put(&mut g, p, n, Zone::Graveyard));
    let top = put(&mut g, p, "Divination", Zone::Library);
    let spell = put(&mut g, p, "Harness Infinity", Zone::Hand);
    begin_cast(&mut g, spell, None, None, &[]);
    let mut counter = g.clone();
    let neg = put(&mut counter, p.other(), "Negate", Zone::Hand);
    priority(&mut counter, p.other());
    begin_cast(&mut counter, neg, None, None, &[Target::Spell(spell)]);
    finish(&mut counter);
    assert_eq!(counter.object_view(old).zone, Zone::Hand);
    assert!(factory(&counter, p, 5472).is_empty());
    reach(&mut g, |g| g.observe(p).library_choice.is_some());
    assert!(g.observe(p.other()).library_choice.is_none());
    let choices = g.observe(p).library_choice.unwrap();
    assert_eq!(choices.remaining.len(), 1);
    assert_eq!(choices.remaining[0].id, top);
    checked(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].library[0], top);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert!(yard.iter().all(|&id| g.object_view(id).zone == Zone::Hand
        && g.observe(p.other()).known_hand.contains(&g.object_ref(id))));
    assert_eq!(
        (
            g.state.players[p.index()].cards_drawn_this_turn,
            g.state.players[p.index()].cards_discarded_this_turn
        ),
        (0, 0)
    );
    let spirits = factory(&g, p, 5472);
    assert_eq!(spirits.len(), 1);
    assert_eq!((spirits[0].power, spirits[0].toughness), (4, 2));
}

#[test]
fn the_five_optional_graveyard_groups_exile_the_resolving_card_with_or_without_returns() {
    let p = Player::P0;
    let mut root = scenario(p);
    let ids = [
        "Short Bow",
        "Phyrexian Arena",
        "Shock",
        "Divination",
        "Mordenkainen",
    ]
    .map(|n| put(&mut root, p, n, Zone::Graveyard));
    let wrong = put(&mut root, p.other(), "Short Bow", Zone::Graveyard);
    let creature = put(&mut root, p, "Grizzly Bears", Zone::Graveyard);
    let spell = put(&mut root, p, "Reconstruct History", Zone::Hand);
    act(&mut root, Action::AnnounceCast { card: spell });
    for id in [creature, wrong, ids[1]] {
        reject(
            &mut root,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    for count in [0, 1, 5] {
        let mut g = root.clone();
        for (index, &id) in ids.iter().enumerate() {
            if index < count {
                act(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(id),
                    },
                );
            } else {
                act(&mut g, Action::FinishTargets);
            }
        }
        pay(&mut g);
        if count == 5 {
            let mut absent = g.clone();
            let exile = put(&mut absent, p, "Return to Nature", Zone::Hand);
            begin_cast(&mut absent, exile, Some(2), None, &[Target::Card(ids[2])]);
            finish(&mut absent);
            assert_eq!(absent.object_view(ids[2]).zone, Zone::Exile);
            assert_eq!(absent.object_view(spell).zone, Zone::Exile);
            assert!(
                ids.iter()
                    .filter(|&&id| id != ids[2])
                    .all(|&id| absent.object_view(id).zone == Zone::Hand)
            );
        }
        finish(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
        for (index, &id) in ids.iter().enumerate() {
            assert_eq!(
                g.object_view(id).zone,
                if index < count {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                }
            );
        }
    }
}

#[test]
fn a_flying_pastcaller_recovers_each_permitted_type_from_its_own_graveyard() {
    let p = Player::P1;
    let mut g = scenario(p);
    let recover =
        ["Stonebound Mentor", "Shock", "Divination"].map(|n| put(&mut g, p, n, Zone::Graveyard));
    let invalid = [
        put(&mut g, p, "Grizzly Bears", Zone::Graveyard),
        put(&mut g, p.other(), "Shock", Zone::Graveyard),
    ];
    let card = put(&mut g, p, "Returned Pastcaller", Zone::Hand);
    begin_cast(&mut g, card, None, None, &[]);
    reach(&mut g, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    reject(&mut g, Action::FinishTargets);
    for id in invalid {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    for id in recover {
        let mut b = g.clone();
        checked(
            &mut b,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
        finish(&mut b);
        assert_eq!(b.object_view(id).zone, Zone::Hand);
        assert_eq!(stats(&b, card), (4, 2));
        assert!(b.keywords(card).contains(Keywords::FLYING));
    }
}

#[test]
fn rises_optional_graveyard_target_can_be_either_players_and_learn_follows_partial_resolution() {
    let p = Player::P1;
    let mut root = scenario(p);
    let victim = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let own = put(&mut root, p, "Shock", Zone::Graveyard);
    let enemy = put(&mut root, p.other(), "Divination", Zone::Graveyard);
    let discard = put(&mut root, p, "Swamp", Zone::Hand);
    let top = put(&mut root, p, "Mountain", Zone::Library);
    let spell = put(&mut root, p, "Rise of Extus", Zone::Hand);
    for chosen in [None, Some(own), Some(enemy)] {
        let mut g = root.clone();
        let mut ts = vec![Target::Card(victim)];
        ts.extend(chosen.map(Target::Card));
        begin_cast(&mut g, spell, None, None, &ts);
        let mut gone = g.clone();
        let bounce = put(&mut gone, p, "Unsummon", Zone::Hand);
        begin_cast(&mut gone, bounce, None, None, &[Target::Card(victim)]);
        if let Some(id) = chosen {
            reach(&mut gone, |g| g.observe(p).decision == "learn");
            assert_eq!(gone.object_view(id).zone, Zone::Exile);
            act(&mut gone, Action::DeclineOutsideCards);
        } else {
            finish(&mut gone);
            assert_eq!(gone.object_view(top).zone, Zone::Library);
        }
        reach(&mut g, |g| g.observe(p).decision == "learn");
        assert_eq!(g.object_view(victim).zone, Zone::Exile);
        for id in [own, enemy] {
            assert_eq!(
                g.object_view(id).zone,
                if Some(id) == chosen {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }
            );
        }
        checked(&mut g, Action::Discard { card: discard });
        finish(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Hand);
    }
}

#[test]
fn a_death_watch_compares_the_dying_objects_value_and_puts_a_cheaper_creature_onto_the_field_tapped()
 {
    let p = Player::P1;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let larger = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let good = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let tie = put(&mut g, p, "Hill Giant", Zone::Library);
    let land = put(&mut g, p, "Swamp", Zone::Library);
    let spell = put(&mut g, p, "Rushed Rebirth", Zone::Hand);
    begin_cast(&mut g, spell, None, None, &[Target::Card(target)]);
    finish(&mut g);
    let copy = put(&mut g, p, "True Polymorph", Zone::Hand);
    begin_cast(
        &mut g,
        copy,
        None,
        None,
        &[Target::Card(target), Target::Card(larger)],
    );
    finish(&mut g);
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    begin_cast(&mut g, kill, None, None, &[Target::Card(target)]);
    reach(&mut g, |g| {
        matches!(g.state.pending, Pending::EffectSearch { .. })
    });
    assert_eq!(g.object_mana_value(target), 1);
    assert_eq!(g.actor(), Some(p));
    assert!(g.observe(p.other()).actions.is_empty());
    for id in [tie, land] {
        reject(&mut g, Action::ChooseSearch { card: id });
    }
    let mut empty = g.clone();
    checked(&mut empty, Action::FinishSearch);
    finish(&mut empty);
    assert_eq!(empty.object_view(good).zone, Zone::Library);
    checked(&mut g, Action::ChooseSearch { card: good });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    finish(&mut g);
    assert_eq!(
        (g.object_view(good).zone, g.object_view(good).tapped),
        (Zone::Battlefield, true)
    );
}

#[test]
fn other_flying_deaths_and_the_actual_departing_counter_collection_choose_controlled_recipients() {
    let p = Player::P0;
    let mut g = scenario(p);
    let flyer = put(&mut g, p, "Shadewing Laureate", Zone::Battlefield);
    assert!(g.keywords(flyer).contains(Keywords::FLYING));
    let recipient = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
    let card = put(&mut g, p, "Spiteful Squad", Zone::Hand);
    begin_cast(&mut g, card, None, None, &[]);
    finish(&mut g);
    assert_eq!(g.counter_count(card, CounterKind::PlusOne), 2);
    assert!(g.keywords(card).contains(Keywords::DEATHTOUCH));
    g.add_counter(card, CounterKind::Charge, 3);
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    begin_cast(&mut g, kill, None, None, &[Target::Card(card)]);
    reach(&mut g, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    choose_target(&mut g, recipient);
    finish(&mut g);
    assert_eq!(g.counter_count(recipient, CounterKind::PlusOne), 2);
    assert_eq!(g.counter_count(recipient, CounterKind::Charge), 3);
    for (owner, name, expected) in [
        (p.other(), "Shivan Dragon", false),
        (p, "Grizzly Bears", false),
        (p, "Shivan Dragon", true),
    ] {
        let mut b = g.clone();
        let victim = put(&mut b, owner, name, Zone::Battlefield);
        let kill = put(&mut b, p, "Murder", Zone::Hand);
        begin_cast(&mut b, kill, None, None, &[Target::Card(victim)]);
        if expected {
            choose_target(&mut b, recipient);
        }
        finish(&mut b);
        assert_eq!(
            b.counter_count(recipient, CounterKind::PlusOne),
            2 + u64::from(expected)
        );
    }
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    begin_cast(&mut g, kill, None, None, &[Target::Card(flyer)]);
    finish(&mut g);
    assert_eq!(g.counter_count(recipient, CounterKind::PlusOne), 2);
}
