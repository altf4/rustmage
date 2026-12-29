//! Costs, recurring sacrifice watchers, and copies of actual death events.
use crate::support::*;
use crate::thb::{aim, branch, pay_card};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
fn reject_cost(g: &mut Game, card: CardId) {
    let object = g.object_ref(card);
    reject(g, Action::ChooseAdditionalCost { object });
}

#[test]
fn lampad_and_soulreaper_can_sacrifice_themselves_and_lampad_gains_a_fixed_one() {
    let p = Player::P0;
    for (name, payment, draw) in [
        ("Lampad of Death's Vigil", [0, 0, 0, 0, 0, 1], false),
        ("Soulreaper of Mogis", [0, 0, 1, 0, 0, 2], true),
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        put(&mut g, p, "Bloodletter of Aclazotz", Zone::Battlefield);
        let wrong = put(&mut g, p, "Underworld Breach", Zone::Battlefield);
        let foreign = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        g.state.players[p.index()].mana = payment;
        branch(&mut g, activate(source));
        reject_cost(&mut g, wrong);
        reject_cost(&mut g, foreign);
        pay_card(&mut g, source);
        pay(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        settle(&mut g);
        assert_eq!(g.hand_count(p), usize::from(draw));
        assert_eq!(g.state.players[p.index()].life, if draw { 20 } else { 21 });
        assert_eq!(
            g.state.players[p.other().index()].life,
            if draw { 20 } else { 18 }
        );
    }
}

#[test]
fn oread_commits_the_private_discard_before_drawing() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Oread of Mountain's Blaze", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Shock", Zone::Hand);
    let top = g.top_library_card(p).unwrap();
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    reject(&mut g, activate(source));
    let cost = put(&mut g, p, "Mountain", Zone::Hand);
    branch(&mut g, activate(source));
    reject_cost(&mut g, foreign);
    pay_card(&mut g, cost);
    let opponent = g.observe(p.other());
    assert!(opponent.additional_cost.is_none());
    assert!(!opponent.objects.iter().any(|o| o.id == cost));
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.object_view(cost).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(p), 0);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
}

#[test]
fn aspirant_counts_land_sacrifices_but_its_own_activation_needs_a_creature_or_enchantment() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Blood Aspirant", Zone::Battlefield);
    let land = put(&mut g, p, "Evolving Wilds", Zone::Battlefield);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enchantment = put(&mut g, p, "Underworld Breach", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let mut fetch = g.clone();
    branch(
        &mut fetch,
        Action::Activate {
            card: land,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    passes(&mut fetch);
    assert_eq!(fetch.counter_count(source, CounterKind::PlusOne), 1);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    branch(&mut g, activate(source));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    aim(&mut g, Target::Card(blocker));
    reject_cost(&mut g, land);
    reject_cost(&mut g, other);
    let mut creature = g.clone();
    pay_card(&mut creature, attacker);
    pay(&mut creature);
    settle(&mut creature);
    assert_eq!(creature.object_view(attacker).zone, Zone::Graveyard);
    assert_eq!(stats(&creature, source), (2, 2));
    pay_card(&mut g, enchantment);
    pay(&mut g);
    assert!(g.object_view(source).tapped);
    assert_eq!(g.object_view(enchantment).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(g.object_view(blocker).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(blocker).damage, 1);
    g.begin_step(Step::BeginCombat);
    passes(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    reject(&mut g, Action::Block { attacker, blocker });
    branch(
        &mut g,
        Action::Block {
            attacker,
            blocker: other,
        },
    );
}

#[test]
fn warleader_requires_another_creature_but_may_sacrifice_any_enchantment() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Skophos Warleader", Zone::Battlefield);
    reject(&mut g, activate(source));
    let body = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enchantment = put(&mut g, p, "Underworld Breach", Zone::Battlefield);
    let mut changed = g.clone();
    let aura = put(&mut changed, p, "One with the Stars", Zone::Hand);
    cast(&mut changed, aura, Some(Target::Card(source)));
    settle(&mut changed);
    assert_eq!(changed.object_view(source).kinds, 32);
    branch(&mut changed, activate(source));
    pay_card(&mut changed, source);
    pay(&mut changed);
    settle(&mut changed);
    assert_eq!(changed.object_view(source).zone, Zone::Graveyard);
    for cost in [body, enchantment] {
        let mut child = g.clone();
        child.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
        branch(&mut child, activate(source));
        reject_cost(&mut child, source);
        pay_card(&mut child, cost);
        pay(&mut child);
        settle(&mut child);
        assert_eq!(child.object_view(cost).zone, Zone::Graveyard);
        assert_eq!(child.state.players[p.index()].mana, [0; 6]);
        assert_eq!(stats(&child, source), (5, 5));
        assert!(child.keywords(source).contains(Keywords::MENACE));
        child.state.step = Step::End;
        passes(&mut child);
        assert_eq!(stats(&child, source), (4, 5));
        assert!(!child.keywords(source).contains(Keywords::MENACE));
    }
}

#[test]
fn shepherd_needs_the_same_dead_card_and_makes_a_one_one_nightmare_without_life_payment() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Nightmare Shepherd", Zone::Battlefield);
    let victim = put(&mut g, p, "Tymaret, Chosen from Death", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    assert!(g.keywords(source).contains(Keywords::FLYING));
    assert_eq!(stats(&g, victim), (2, 4));
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    for id in [foreign, source] {
        let mut no_trigger = g.clone();
        cast(&mut no_trigger, kill, Some(Target::Card(id)));
        passes(&mut no_trigger);
        assert!(no_trigger.state.stack.is_empty());
    }
    cast(&mut g, kill, Some(Target::Card(victim)));
    passes(&mut g);
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Exile);
    stale.move_object(victim, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.controlled_token_ids(p).count(), 0);
    assert_eq!(stale.object_view(victim).zone, Zone::Graveyard);
    passes(&mut g);
    let mut declined = g.clone();
    branch(&mut declined, Action::DeclineResolutionLife);
    assert_eq!(declined.controlled_token_ids(p).count(), 0);
    assert_eq!(declined.object_view(victim).zone, Zone::Graveyard);
    branch(&mut g, Action::PayResolutionLife);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 20);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    let copy = g.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&g, copy), (1, 1));
    assert!(g.has_subtype(copy, "Demigod") && g.has_subtype(copy, "Nightmare"));
    assert!(g.legal_actions().contains(&activate(copy)));
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(copy)));
    passes(&mut g);
    assert!(g.state.stack.is_empty());
    assert_eq!(g.controlled_token_ids(p).count(), 0);
}

#[test]
fn shaman_may_pay_and_sacrifice_itself_to_reveal_until_the_next_nonland_permanent() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Dreamshaper Shaman", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let mut foreign = g.clone();
    foreign.state.active = p.other();
    foreign.begin_step(Step::End);
    foreign.prepare_triggers();
    assert!(foreign.state.stack.is_empty());
    let payment = [0, 0, 0, 1, 0, 2];
    for hit in [false, true] {
        let mut child = g.clone();
        let pair = hit.then(|| {
            let untouched = put(&mut child, p, "Hill Giant", Zone::Library);
            let artifact = put(&mut child, p, "Swiftfoot Boots", Zone::Library);
            (untouched, artifact)
        });
        let skipped = put(&mut child, p, "Valgavoth's Lair", Zone::Library);
        let instant = put(&mut child, p, "Opt", Zone::Library);
        let rng = child.state.rng;
        child.state.players[p.index()].mana = payment;
        child.begin_step(Step::End);
        child.prepare_triggers();
        passes(&mut child);
        let mut declined = child.clone();
        branch(&mut declined, Action::DeclineResolutionMana);
        assert!(declined.on_battlefield(source));
        assert_eq!(declined.state.players[p.index()].mana, payment);
        assert_eq!(declined.top_library_card(p), Some(instant));
        assert_eq!(declined.state.rng, rng);
        reject_cost(&mut child, land);
        pay_card(&mut child, source);
        reject(&mut child, Action::PayResolutionMana { payment: [0; 6] });
        assert!(child.on_battlefield(source));
        branch(&mut child, Action::PayResolutionMana { payment });
        if let Some((_, card)) = pair {
            let pick = Action::SelectLibrary { card };
            if child.legal_actions().contains(&pick) {
                reject(&mut child, Action::SelectLibrary { card: skipped });
                branch(&mut child, pick);
            }
        }
        if child
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            branch(&mut child, Action::FinishLibrarySelection);
        }
        settle(&mut child);
        assert_ne!(child.state.rng, rng);
        assert_eq!(child.object_view(source).zone, Zone::Graveyard);
        assert_eq!(child.state.players[p.index()].mana, [0; 6]);
        if let Some((untouched, artifact)) = pair {
            assert!(child.on_battlefield(artifact));
            assert_eq!(child.top_library_card(p), Some(untouched));
            let library = &child.state.players[p.index()].library;
            assert!(library[..2].contains(&skipped) && library[..2].contains(&instant));
        } else {
            assert_eq!(child.state.players[p.index()].library.len(), 10);
            assert_eq!(child.object_view(instant).zone, Zone::Library);
        }
    }
}
