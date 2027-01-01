//! Charge mana, equipment grants, defender and the legendary anthem.
use crate::{
    forks::{aim, branch},
    support::*,
};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn cornucopia(g: &mut Game, value: u32) -> CardId {
    let card = put(g, P, "Astral Cornucopia", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3 * value];
    act(g, Action::AnnounceCast { card });
    reject(g, Action::ChooseX { value: value + 1 });
    branch(g, Action::ChooseX { value });
    pay(g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(g);
    card
}
fn tap_for(card: CardId, production: [u32; 6]) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production,
    }
}
#[test]
fn cornucopia_charges_once_per_triple_and_uses_one_color_at_the_current_count() {
    let mut g = scenario(P);
    let card = cornucopia(&mut g, 2);
    assert_eq!(g.counter_count(card, CounterKind::Charge), 2);
    reject(&mut g, tap_for(card, [1, 1, 0, 0, 0, 0]));
    reject(&mut g, tap_for(card, [0, 0, 0, 0, 0, 2]));
    for color in 0..5 {
        let mut mana = [0; 6];
        mana[color] = 2;
        let mut fork = g.clone();
        branch(&mut fork, tap_for(card, mana));
        assert_eq!(fork.state.players[0].mana, mana);
        assert!(fork.object_view(card).tapped);
    }
    g.add_counter(card, CounterKind::Charge, 1);
    reject(&mut g, tap_for(card, [2, 0, 0, 0, 0, 0]));
    branch(&mut g, tap_for(card, [3, 0, 0, 0, 0, 0]));
    let mut doubled = scenario(P);
    put(&mut doubled, P, "Doubling Season", Zone::Battlefield);
    let id = cornucopia(&mut doubled, 2);
    assert_eq!(doubled.counter_count(id, CounterKind::Charge), 4);
    doubled.move_object(id, Zone::Exile);
    doubled.move_object(id, Zone::Battlefield);
    assert_eq!(doubled.counter_count(id, CounterKind::Charge), 0);
}

#[test]
fn a_zero_charge_cornucopia_can_tap_while_two_charges_can_fund_double_blue() {
    let mut zero = scenario(P);
    let empty = cornucopia(&mut zero, 0);
    assert_eq!(zero.counter_count(empty, CounterKind::Charge), 0);
    branch(&mut zero, tap_for(empty, [0; 6]));
    assert!(zero.object_view(empty).tapped);
    assert_eq!(zero.state.players[0].mana, [0; 6]);

    let mut g = scenario(P);
    let rock = cornucopia(&mut g, 2);
    let card = put(&mut g, P, "Mindreaver", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    let id = g.observe(P).attempt.unwrap().attempt_id;
    let result = g
        .auto_pay_mana(P, g.revision(), id, &AutoTapOptions::default())
        .unwrap();
    assert!(
        matches!(
            result.status,
            AutoTapStatus::Paid | AutoTapStatus::Completed
        ),
        "{result:?}"
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    settle(&mut g);
    assert!(g.object_view(rock).tapped);
    assert_eq!(g.object_view(card).zone, Zone::Battlefield);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

fn equip(g: &mut Game, equipment: CardId, creature: CardId) {
    let before = g.state.players[0].mana.iter().sum::<u32>();
    act(g, activate(equipment));
    aim(g, Target::Card(creature));
    pay(g);
    settle(g);
    assert_eq!(g.state.players[0].mana.iter().sum::<u32>(), before - 2);
    assert_eq!(
        g.state.objects[equipment as usize].attached_to,
        Some(g.object_ref(creature))
    );
}

#[test]
fn gorgons_head_moves_deathtouch_without_lifelink_and_applies_to_noncombat_damage() {
    let mut g = scenario(P);
    let head = put(&mut g, P, "Gorgon's Head", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let archer = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let dragon = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    let bow = put(&mut g, P, "Viridian Longbow", Zone::Battlefield);
    let mut bad = g.clone();
    branch(&mut bad, activate(head));
    reject(
        &mut bad,
        Action::ChooseTarget {
            target: Target::Card(dragon),
        },
    );
    equip(&mut g, head, bear);
    assert!(g.keywords(bear).contains(Keywords::DEATHTOUCH));
    equip(&mut g, head, archer);
    assert!(!g.keywords(bear).contains(Keywords::DEATHTOUCH));
    assert!(g.keywords(archer).contains(Keywords::DEATHTOUCH));
    assert!(g.attach_equipment(g.object_ref(bow), g.object_ref(archer)));
    let grantor = g.object_ref(bow);
    branch(
        &mut g,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 1,
        },
    );
    aim(&mut g, Target::Card(dragon));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    let mut unequipped = g.clone();
    unequipped.move_object(head, Zone::Graveyard);
    settle(&mut unequipped);
    assert_eq!(unequipped.object_view(dragon).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(dragon).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].life, 20);
}

#[test]
fn pillar_attacks_only_while_enchanted_and_keeps_defender_after_declaration() {
    let mut g = scenario(P);
    let pillar = put(&mut g, P, "Pillar of War", Zone::Battlefield);
    let head = put(&mut g, P, "Gorgon's Head", Zone::Battlefield);
    equip(&mut g, head, pillar);
    assert_eq!(stats(&g, pillar), (3, 3));
    let attack = Action::Attack { card: pillar };
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    reject(&mut g, attack.clone());
    let aura = put(&mut g, Q, "Aqueous Form", Zone::Battlefield);
    g.reattach_battlefield_aura(g.object_ref(aura), g.object_ref(pillar));
    assert!(g.keywords(pillar).contains(Keywords::DEFENDER));
    let mut lost = g.clone();
    lost.move_object(aura, Zone::Graveyard);
    reject(&mut lost, attack.clone());
    branch(&mut g, attack);
    branch(&mut g, Action::FinishAttackers);
    g.move_object(aura, Zone::Graveyard);
    assert!(g.keywords(pillar).contains(Keywords::DEFENDER));
    assert_eq!(g.state.attackers[0].card, pillar);
}

#[test]
fn lyre_charges_and_taps_the_bearer_then_inspired_fires_even_after_it_moves() {
    let mut g = scenario(P);
    let lyre = put(&mut g, P, "Siren Song Lyre", Zone::Battlefield);
    let seer = put(&mut g, P, "Pain Seer", Zone::Battlefield);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let sick = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, sick, None);
    settle(&mut g);
    let use_lyre = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(lyre),
        ability: 1,
    };
    equip(&mut g, lyre, sick);
    reject(&mut g, use_lyre.clone());
    equip(&mut g, lyre, seer);
    let before = g.state.players[0].mana.iter().sum::<u32>();
    branch(&mut g, use_lyre.clone());
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(lyre),
        },
    );
    aim(&mut g, Target::Card(foe));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana.iter().sum::<u32>(), before - 2);
    assert!(g.object_view(seer).tapped);
    assert!(!g.object_view(lyre).tapped);
    assert!(!g.object_view(foe).tapped);
    assert!(g.attach_equipment(g.object_ref(lyre), g.object_ref(sick)));
    settle(&mut g);
    assert!(g.object_view(foe).tapped);
    reject(&mut g, use_lyre);
    let top = put(&mut g, P, "Shock", Zone::Library);
    let crypsis = put(&mut g, P, "Crypsis", Zone::Hand);
    cast(&mut g, crypsis, Some(Target::Card(seer)));
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(g.state.players[0].life, 19);
}

const PODIUM: &str = "Heroes' Podium";
const YARGLE: &str = "Yargle, Glutton of Urborg";

#[test]
fn podium_counts_other_legendary_creatures_even_when_animated_or_changing_control() {
    let mut g = scenario(P);
    let podium = put(&mut g, P, PODIUM, Zone::Battlefield);
    let frog = put(&mut g, P, YARGLE, Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut g, Q, "Krenko, Mob Boss", Zone::Battlefield);
    assert_eq!(stats(&g, frog), (9, 3));
    let king = put(&mut g, P, "Brimaz, King of Oreskos", Zone::Battlefield);
    assert_eq!(stats(&g, frog), (10, 4));
    assert_eq!(stats(&g, king), (4, 5));
    assert_eq!(stats(&g, bear), (2, 2));
    assert_eq!(stats(&g, rival), (3, 3));
    let aura = put(&mut g, P, "Ensoul Artifact", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(podium)));
    settle(&mut g);
    assert_eq!(stats(&g, podium), (7, 7));
    assert_eq!(stats(&g, frog), (11, 5));
    g.change_controller(g.object_ref(podium), Q);
    assert_eq!(stats(&g, podium), (6, 6));
    assert_eq!(stats(&g, rival), (4, 4));
    assert_eq!(stats(&g, frog), (9, 3));
    let other = put(&mut g, Q, PODIUM, Zone::Battlefield);
    g.state_based_actions();
    let object = g.object_ref(other);
    branch(&mut g, Action::KeepLegend { object });
    assert_eq!(g.object_view(podium).zone, Zone::Graveyard);
    assert_eq!(stats(&g, rival), (3, 3));
}

#[test]
fn podium_counts_only_creatures_while_a_god_gains_and_loses_devotion() {
    let mut g = scenario(P);
    put(&mut g, P, PODIUM, Zone::Battlefield);
    let frog = put(&mut g, P, YARGLE, Zone::Battlefield);
    let god = put(&mut g, P, "Mogis, God of Slaughter", Zone::Battlefield);
    assert!(!g.object_view(god).is_creature());
    assert_eq!(stats(&g, frog), (9, 3));
    let first = put(&mut g, P, "Boggart Brute", Zone::Battlefield);
    let second = put(&mut g, P, "Phyrexian Obliterator", Zone::Battlefield);
    assert!(g.object_view(god).is_creature());
    assert_eq!(stats(&g, frog), (10, 4));
    assert_eq!(stats(&g, god), (8, 6));
    assert_eq!(stats(&g, first), (3, 2));
    g.move_object(second, Zone::Graveyard);
    assert_eq!(stats(&g, frog), (9, 3));
}

#[test]
fn podium_reuses_the_same_legendary_count_across_a_wide_pre_legend_rule_board() {
    for (sources, width) in [(1, 171), (40, 40), (171, 40), (40, 171), (171, 171)] {
        let mut g = scenario(P);
        for _ in 0..sources {
            put(&mut g, P, PODIUM, Zone::Battlefield);
        }
        let legends: Vec<_> = (0..width)
            .map(|_| put(&mut g, P, YARGLE, Zone::Battlefield))
            .collect();
        let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        for attacking in [false, true] {
            if attacking {
                for &card in &legends {
                    g.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(Q)),
                        blocked: false,
                    });
                }
            }
            Game::limit_next_legality_check(200 * g.state.objects.len());
            g.check_work(|| ability_evaluation::evaluate_abilities(&g))
                .expect("one complete ability evaluation");
            Game::take_layered_stat_work();
            Game::limit_next_legality_check(200 * g.state.objects.len());
            g.check_work(|| {
                let q = g.characteristic_query();
                for &id in &legends {
                    assert_eq!(q.stats(id).power, 9 + (width - 1) * sources);
                }
                assert_eq!(q.stats(bear).power, 2);
            })
            .expect("the legendary count is shared across recipients");
            let (visits, walks) = Game::take_layered_stat_work();
            assert!(
                visits <= 3 * g.state.objects.len(),
                "{visits} provider visits"
            );
            assert_eq!(walks, 1);
        }
        g.change_controller(g.object_ref(legends[0]), Q);
        assert_eq!(stats(&g, legends[1]).0, 9 + (width - 2) * sources);
        assert_eq!(stats(&g, legends[0]).0, 9);
    }
}

fn look(g: &mut Game, podium: CardId, value: u32) {
    g.state.players[0].mana = [0, 0, 0, 0, 0, value];
    branch(g, activate(podium));
    reject(g, Action::ChooseX { value: value + 1 });
    branch(g, Action::ChooseX { value });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert!(g.object_view(podium).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn podium_looks_privately_for_a_legendary_creature_with_optional_random_bottom() {
    let mut g = scenario(P);
    let podium = put(&mut g, P, PODIUM, Zone::Battlefield);
    let outside = put(&mut g, P, YARGLE, Zone::Library);
    let artifact = put(&mut g, P, PODIUM, Zone::Library);
    let legend = put(&mut g, P, "Brimaz, King of Oreskos", Zone::Library);
    let bear = put(&mut g, P, "Bear Cub", Zone::Library);
    let mut zero = g.clone();
    look(&mut zero, podium, 0);
    assert_eq!(zero.state.players[0].library, g.state.players[0].library);
    assert!(zero.observe(P).library_selection.is_none());
    look(&mut g, podium, 3);
    assert!(g.observe(Q).library_selection.is_none());
    let view = g.observe(P).library_selection.unwrap();
    assert!(view.reveal && !view.public);
    assert_eq!(
        view.remaining.iter().map(|c| c.id).collect::<Vec<_>>(),
        [bear, legend, artifact]
    );
    for card in [outside, bear, artifact] {
        reject(&mut g, Action::SelectLibrary { card });
    }
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishLibrarySelection);
    settle(&mut decline);
    assert_eq!(decline.state.players[0].library.last(), Some(&outside));
    for card in [legend, bear, artifact] {
        assert!(decline.state.players[0].library[..3].contains(&card));
    }
    branch(&mut g, Action::SelectLibrary { card: legend });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        branch(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(legend).zone, Zone::Hand);
    assert_eq!(g.state.players[0].library.last(), Some(&outside));
    for card in [bear, artifact] {
        assert!(g.state.players[0].library[..2].contains(&card));
    }
}

#[test]
fn podium_can_look_past_the_end_and_reveal_an_expensive_creature() {
    let mut g = scenario(P);
    let podium = put(&mut g, P, PODIUM, Zone::Battlefield);
    while let Some(&id) = g.state.players[0].library.last() {
        g.move_object(id, Zone::Graveyard);
    }
    let frog = put(&mut g, P, YARGLE, Zone::Library);
    look(&mut g, podium, 2);
    branch(&mut g, Action::SelectLibrary { card: frog });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        branch(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert!(g.state.players[0].library.is_empty());
    assert_eq!(g.object_view(frog).zone, Zone::Hand);
}

#[test]
fn the_bearers_controller_can_copy_and_retarget_the_lyre_activation() {
    let mut g = scenario(P);
    let lyre = put(&mut g, Q, "Siren Song Lyre", Zone::Battlefield);
    let musician = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let engine = put(&mut g, P, "Lithoform Engine", Zone::Battlefield);
    let [first, second] = [(); 2].map(|_| put(&mut g, Q, "Hill Giant", Zone::Battlefield));
    let grantor = g.object_ref(lyre);
    assert!(g.attach_equipment(grantor, g.object_ref(musician)));
    let play = Action::AnnounceAttachedAbility {
        grantor,
        ability: 1,
    };
    let mut equipment_controller = g.clone();
    act(&mut equipment_controller, Action::Pass);
    reject(&mut equipment_controller, play.clone());
    branch(&mut g, play);
    aim(&mut g, Target::Card(first));
    pay(&mut g);
    let original = g.state.stack.last().unwrap().id;
    act(&mut g, activate(engine));
    aim(&mut g, Target::Stack(original));
    pay(&mut g);
    g.move_object(lyre, Zone::Graveyard);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(second),
        },
    );
    branch(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    for card in [musician, first, second, engine] {
        assert!(g.object_view(card).tapped);
    }
    assert_eq!(g.state.players[0].mana.iter().sum::<u32>(), 44);
    assert_eq!(g.state.players[1].mana, [8; 6]);
}
