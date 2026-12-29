//! Escape replacements and the triggered and activated abilities around them.
use crate::support::*;
use crate::thb::{branch, escape_action, pay_card, pay_escape};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn escape(g: &mut Game, p: Player, name: &str, pool: Mana, number: usize) -> CardId {
    let id = put(g, p, name, Zone::Graveyard);
    g.state.players[p.index()].mana = pool;
    let action = escape_action(g, id, None);
    let fuel: Vec<_> = (0..number)
        .map(|_| put(g, p, "Forest", Zone::Graveyard))
        .collect();
    branch(g, action);
    pay_escape(g, &fuel);
    assert!(g.object_view(id).escaped);
    assert!(fuel.iter().all(|&id| g.object_view(id).zone == Zone::Exile));
    assert_eq!(g.state.players[p.index()].mana, [0; 6], "{name}");
    pass_pair(g);
    id
}

#[test]
fn pharikas_spawn_only_makes_the_opponent_sacrifice_after_escape() {
    let p = Player::P1;
    let mut g = scenario(p);
    let gorgon = put(&mut g, p.other(), "Pharika's Spawn", Zone::Battlefield);
    let first = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let normal = put(&mut g, p, "Pharika's Spawn", Zone::Hand);
    cast(&mut g, normal, None);
    settle(&mut g);
    assert_eq!(stats(&g, normal), (3, 4));
    assert_eq!(g.counter_count(normal, CounterKind::PlusOne), 0);
    let escaped = escape(&mut g, p, "Pharika's Spawn", [0, 0, 1, 0, 0, 5], 3);
    assert_eq!(stats(&g, escaped), (5, 6));
    assert_eq!(g.counter_count(escaped, CounterKind::PlusOne), 2);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(p.other()));
    for id in [gorgon, normal, escaped] {
        let object = g.object_ref(id);
        reject(&mut g, Action::Sacrifice { object });
    }
    for (picked, kept) in [(first, second), (second, first)] {
        let mut child = g.clone();
        let object = child.object_ref(picked);
        branch(&mut child, Action::Sacrifice { object });
        settle(&mut child);
        assert_eq!(child.object_view(picked).zone, Zone::Graveyard);
        assert_eq!(child.object_view(kept).zone, Zone::Battlefield);
        assert_eq!(child.object_view(gorgon).zone, Zone::Battlefield);
    }
}

#[test]
fn woe_strider_sacrifices_another_creature_and_both_it_and_piper_make_goats() {
    let p = Player::P0;
    let mut g = scenario(p);
    let strider = escape(&mut g, p, "Woe Strider", [0, 0, 2, 0, 0, 3], 4);
    settle(&mut g);
    assert_eq!(stats(&g, strider), (5, 4));
    assert_eq!(g.counter_count(strider, CounterKind::PlusOne), 2);
    assert_eq!(g.controlled_token_ids(p).count(), 1);
    let piper = put(&mut g, p, "Discordant Piper", Zone::Battlefield);
    let top = put(&mut g, p, "Swamp", Zone::Library);
    branch(
        &mut g,
        Action::AnnounceActivate {
            card: strider,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let object = g.object_ref(strider);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    pay_card(&mut g, piper);
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    assert_eq!(g.object_view(piper).zone, Zone::Graveyard);
    pass_pair(&mut g);
    let tokens: Vec<_> = g.controlled_token_ids(p).collect();
    assert_eq!(tokens.len(), 2);
    for id in tokens {
        let goat = g.object_view(id);
        assert_eq!(goat.card, Card::from_catalogue_id(10344));
        assert!(goat.has_subtype("Goat") && !goat.tapped);
        assert_eq!((goat.colors, goat.power, goat.toughness), (1, 0, 1));
    }
    pass_pair(&mut g);
    branch(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].library[0], top);
}

#[test]
fn ox_of_agonas_exiles_eight_then_replaces_even_an_empty_hand() {
    let p = Player::P1;
    for count in [0, 2] {
        let mut g = scenario(p);
        let old: Vec<_> = (0..count)
            .map(|_| put(&mut g, p, "Island", Zone::Hand))
            .collect();
        let ox = put(&mut g, p, "Ox of Agonas", Zone::Graveyard);
        let action = escape_action(&g, ox, None);
        let mut fuel: Vec<_> = (0..7)
            .map(|_| put(&mut g, p, "Forest", Zone::Graveyard))
            .collect();
        reject(&mut g, action.clone());
        fuel.push(put(&mut g, p, "Mountain", Zone::Graveyard));
        g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
        reject(&mut g, action.clone());
        g.state.players[p.index()].mana = [0, 0, 0, 2, 0, 0];
        branch(&mut g, action);
        pay_escape(&mut g, &fuel);
        pass_pair(&mut g);
        pass_pair(&mut g);
        for &card in &old {
            branch(&mut g, Action::Discard { card });
        }
        settle(&mut g);
        assert_eq!(stats(&g, ox), (5, 3));
        assert_eq!(g.counter_count(ox, CounterKind::PlusOne), 1);
        assert_eq!(g.hand_count(p), 3);
        assert!(fuel.iter().all(|&id| g.object_view(id).zone == Zone::Exile));
        assert!(
            old.iter()
                .all(|&id| g.object_view(id).zone == Zone::Graveyard)
        );
        assert_eq!(g.state.players[p.index()].library.len(), 5);
    }
}

#[test]
fn phoenix_flies_and_can_attack_immediately_with_a_temporary_boost() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = escape(&mut g, p, "Phoenix of Ash", [0, 0, 0, 2, 0, 2], 3);
    assert_eq!(stats(&g, id), (3, 3));
    assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    assert!(
        g.keywords(id)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    let payment = [0, 0, 0, 1, 0, 2];
    g.state.players[p.index()].mana = payment;
    branch(
        &mut g,
        Action::Activate {
            card: id,
            ability: 0,
            counter_payment: Counters::default(),
            payment,
            target: None,
        },
    );
    settle(&mut g);
    assert_eq!(stats(&g, id), (5, 3));
    let mut combat = g.clone();
    combat.begin_step(Step::BeginCombat);
    pass_pair(&mut combat);
    branch(&mut combat, Action::Attack { card: id });
    g.state.step = Step::End;
    pass_pair(&mut g);
    assert_eq!(stats(&g, id), (3, 3));
}

#[test]
fn rage_hound_must_attack_after_summoning_sickness_ends() {
    let p = Player::P0;
    let mut g = scenario(p);
    let card = escape(&mut g, p, "Underworld Rage-Hound", [0, 0, 0, 1, 0, 3], 3);
    assert_eq!(stats(&g, card), (4, 2));
    assert_eq!(g.counter_count(card, CounterKind::PlusOne), 1);
    for sick in [true, false] {
        let mut combat = g.clone();
        combat.state.objects[card as usize].summoning_sick = sick;
        combat.begin_step(Step::BeginCombat);
        pass_pair(&mut combat);
        if sick {
            reject(&mut combat, Action::Attack { card });
        } else {
            reject(&mut combat, Action::FinishAttackers);
            branch(&mut combat, Action::Attack { card });
            act(&mut combat, Action::FinishAttackers);
        }
    }
}

#[test]
fn charger_and_satyr_from_the_graveyard_cannot_block() {
    let p = Player::P1;
    let mut g = scenario(p);
    let charger = escape(&mut g, p, "Underworld Charger", [0, 0, 1, 0, 0, 4], 3);
    assert_eq!(stats(&g, charger), (5, 5));
    assert_eq!(g.counter_count(charger, CounterKind::PlusOne), 2);
    let spell = escape(&mut g, p, "Satyr's Cunning", [0, 0, 0, 1, 0, 2], 2);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    let satyr = g.controlled_token_ids(p).next().unwrap();
    let token = g.object_view(satyr);
    assert!(token.has_subtype("Satyr") && !token.tapped);
    assert_eq!((token.colors, token.power, token.toughness), (8, 1, 1));
    let attacker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let legal = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.state.active = p.other();
    g.state.priority = p.other();
    g.begin_step(Step::BeginCombat);
    pass_pair(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    pass_pair(&mut g);
    for blocker in [charger, satyr] {
        reject(&mut g, Action::Block { attacker, blocker });
    }
    branch(
        &mut g,
        Action::Block {
            attacker,
            blocker: legal,
        },
    );
}
