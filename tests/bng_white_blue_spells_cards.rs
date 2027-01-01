use crate::{forks::branch, support::*};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
fn finish(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    pay(g);
}

#[test]
fn reward_snapshots_white_devotion_at_resolution_and_spends_it_across_hits() {
    let mut g = scenario(P);
    let friend = put(&mut g, P, "Aegis Turtle", Zone::Battlefield);
    let first = put(&mut g, P, "Knight of the White Orchid", Zone::Battlefield);
    let reward = put(&mut g, P, "Acolyte's Reward", Zone::Hand);
    announce(&mut g, reward, &[Target::Card(friend), Target::Player(Q)]);
    let second = put(&mut g, P, "Judge's Familiar", Zone::Battlefield);
    let mut zero = g.clone();
    for id in [first, second] {
        zero.move_object(id, Zone::Graveyard);
    }
    settle(&mut zero);
    assert!(zero.observe(P).prevention_damage_shields.is_empty());
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    for id in [first, second, reward] {
        g.move_object(id, Zone::Exile);
    }
    for (life, damage) in [(18, 0), (17, 1), (17, 3)] {
        let shock = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(friend)));
        settle(&mut g);
        assert_eq!(g.state.players[1].life, life);
        assert_eq!(g.object_view(friend).damage, damage);
    }
    assert!(g.observe(P).prevention_damage_shields.is_empty());
}

#[test]
fn reward_tracks_the_second_target_independently_of_the_protected_creature() {
    let mut g = scenario(P);
    let shielded = put(&mut g, P, "Aegis Turtle", Zone::Battlefield);
    put(&mut g, P, "Knight of the White Orchid", Zone::Battlefield);
    let endpoint = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P, "Acolyte's Reward", Zone::Hand);
    announce(
        &mut g,
        spell,
        &[Target::Card(shielded), Target::Card(endpoint)],
    );
    let mut lost = g.clone();
    lost.move_object(shielded, Zone::Exile);
    settle(&mut lost);
    assert!(lost.observe(P).prevention_damage_shields.is_empty());
    for blink in [true, false] {
        let mut child = g.clone();
        if blink {
            child.move_object(endpoint, Zone::Exile);
            child.move_object(endpoint, Zone::Battlefield);
        }
        settle(&mut child);
        child.state.objects[endpoint as usize].gained_keywords = Keywords::HEXPROOF;
        let shock = put(&mut child, P, "Shock", Zone::Hand);
        cast(&mut child, shock, Some(Target::Card(shielded)));
        settle(&mut child);
        assert_eq!(child.object_view(shielded).damage, 0);
        assert_eq!(
            child.object_view(endpoint).damage,
            if blink { 0 } else { 2 }
        );
    }
}

#[test]
fn dawn_to_dusk_all_mode_combinations_resolve_only_the_legal_groups() {
    for mode in 0..3 {
        let mut g = scenario(P);
        let own = put(&mut g, P, "Flight", Zone::Graveyard);
        let theirs = put(&mut g, Q, "Flight", Zone::Graveyard);
        let field = put(&mut g, Q, "Leyline of the Void", Zone::Battlefield);
        let card = put(&mut g, P, "Dawn to Dusk", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        branch(&mut g, Action::ChooseMode { mode });
        if mode != 1 {
            reject(&mut g, target(theirs));
            act(&mut g, target(own));
        }
        if mode != 0 {
            act(&mut g, target(field));
        }
        finish(&mut g);
        if mode == 2 {
            for invalid in [own, field] {
                let mut lost = g.clone();
                lost.move_object(invalid, Zone::Exile);
                settle(&mut lost);
                assert_eq!(lost.object_view(invalid).zone, Zone::Exile);
                if invalid == own {
                    assert_eq!(lost.object_view(field).zone, Zone::Graveyard);
                } else {
                    assert_eq!(lost.object_view(own).zone, Zone::Hand);
                }
            }
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(own).zone,
            if mode == 1 {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
        assert_eq!(
            g.object_view(field).zone,
            if mode == 0 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

fn scry_two(g: &mut Game, top: CardId, second: CardId) {
    assert!(
        !g.observe(Q)
            .objects
            .iter()
            .any(|v| v.id == top || v.id == second)
    );
    branch(
        g,
        Action::ArrangeLibrary {
            card: second,
            destination: LibraryDestination::Top,
        },
    );
    act(
        g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(g.state.players[0].library.first(), Some(&top));
    assert_eq!(g.top_library_card(P), Some(second));
}

#[test]
fn fated_spells_scry_after_their_effect_only_on_own_turn() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let body = put(&mut g, P, "Wind Drake", Zone::Battlefield);
        g.state.objects[body as usize].tapped = true;
        g.add_counter(body, CounterKind::PlusOne, 2);
        let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let survivor = put(&mut g, P, "Brash Taunter", Zone::Battlefield);
        let walker = put(&mut g, Q, "Sorin, Solemn Visitor", Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 4);
        let land = put(&mut g, Q, "Island", Zone::Battlefield);
        let second = put(&mut g, P, "Swamp", Zone::Library);
        let top = put(&mut g, P, "Mountain", Zone::Library);
        if active == Q {
            act(&mut g, Action::Pass);
        }
        let mut copy = g.clone();
        let card = put(&mut copy, P, "Fated Infatuation", Zone::Hand);
        act(&mut copy, Action::AnnounceCast { card });
        reject(&mut copy, target(enemy));
        act(&mut copy, target(body));
        finish(&mut copy);
        let mut lost = copy.clone();
        lost.move_object(body, Zone::Graveyard);
        settle(&mut lost);
        assert_eq!(lost.top_library_card(P), Some(top));
        assert_eq!(lost.controlled_token_ids(P).count(), 0);
        passes(&mut copy);
        let token = copy.controlled_token_ids(P).next().unwrap();
        assert_eq!(stats(&copy, token), (2, 2));
        assert!(copy.keywords(token).contains(Keywords::FLYING));
        assert!(!copy.object_view(token).tapped);
        assert_eq!(copy.counter_count(token, CounterKind::PlusOne), 0);

        let wipe = put(&mut g, P, "Fated Retribution", Zone::Hand);
        cast(&mut g, wipe, None);
        passes(&mut g);
        for id in [body, enemy, walker] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        for id in [land, survivor] {
            assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        }
        for child in [&mut g, &mut copy] {
            if active == P {
                scry_two(child, top, second);
            } else {
                assert_eq!(child.top_library_card(P), Some(top));
            }
            settle(child);
        }
    }
}

#[test]
fn fated_infatuation_checks_the_legend_rule_on_the_copied_recipe() {
    let mut g = scenario(Q);
    let original = put(&mut g, P, "Brimaz, King of Oreskos", Zone::Battlefield);
    let copy = put(&mut g, P, "Fated Infatuation", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, copy, Some(Target::Card(original)));
    passes(&mut g);
    let token = g.controlled_token_ids(P).next().unwrap();
    let object = g.object_ref(token);
    branch(&mut g, Action::KeepLegend { object });
    settle(&mut g);
    assert_eq!(g.object_view(original).zone, Zone::Graveyard);
    assert_eq!(stats(&g, token), (3, 4));
    assert!(g.keywords(token).contains(Keywords::VIGILANCE));
}

#[test]
fn glimpse_taps_exactly_x_distinct_creatures_then_scries_even_for_zero() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let top = put(&mut g, P, "Mountain", Zone::Library);
    let card = put(&mut g, P, "Glimpse the Sun God", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    let mut zero = g.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    finish(&mut zero);
    passes(&mut zero);
    let bottom = Action::ArrangeLibrary {
        card: top,
        destination: LibraryDestination::Bottom,
    };
    branch(&mut zero, bottom.clone());
    assert_eq!(zero.state.players[0].library.first(), Some(&top));
    assert!(!zero.object_view(a).tapped);
    act(&mut g, Action::ChooseX { value: 2 });
    act(&mut g, target(a));
    reject(&mut g, target(a));
    reject(&mut g, Action::FinishTargets);
    act(&mut g, target(b));
    finish(&mut g);
    let mut all_lost = g.clone();
    for id in [a, b] {
        all_lost.move_object(id, Zone::Exile);
    }
    settle(&mut all_lost);
    assert_eq!(all_lost.top_library_card(P), Some(top));
    let mut partial = g.clone();
    partial.move_object(a, Zone::Hand);
    for child in [&mut g, &mut partial] {
        passes(child);
        assert!(child.object_view(b).tapped);
        assert_eq!(child.object_view(a).tapped, child.on_battlefield(a));
        act(child, bottom.clone());
        settle(child);
    }
}

#[test]
fn rebuff_counts_current_blue_devotion_and_asks_the_controller_to_pay() {
    for (name, devotion, paid, survives) in [
        ("Hill Giant", 0, true, true),
        ("Hill Giant", 3, true, true),
        ("Hill Giant", 3, false, false),
        ("Shifting Ceratops", 3, false, true),
    ] {
        let mut g = scenario(Q);
        let spell = put(&mut g, Q, name, Zone::Hand);
        let rebuff = put(&mut g, P, "Thassa's Rebuff", Zone::Hand);
        let initial = put(&mut g, P, "Wind Drake", Zone::Battlefield);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        cast(&mut g, rebuff, Some(Target::Spell(spell)));
        g.move_object(initial, Zone::Graveyard);
        if devotion != 0 {
            put(&mut g, P, "Judge's Familiar", Zone::Battlefield);
            put(&mut g, P, "Kraken of the Straits", Zone::Battlefield);
        }
        let payment = [0, 0, 0, 0, 0, devotion];
        g.state.players[1].mana = payment;
        passes(&mut g);
        if devotion != 0
            || g.legal_actions()
                .contains(&Action::PayResolutionMana { payment })
        {
            assert_eq!(g.actor(), Some(Q));
            if devotion != 0 {
                reject(
                    &mut g,
                    Action::PayResolutionMana {
                        payment: [0, 0, 0, 0, 0, 2],
                    },
                );
            }
            branch(
                &mut g,
                if paid {
                    Action::PayResolutionMana { payment }
                } else {
                    Action::DeclineResolutionMana
                },
            );
        }
        settle(&mut g);
        assert_eq!(g.on_battlefield(spell), survives);
        assert_eq!(g.state.players[1].mana[5], if paid { 0 } else { devotion });
    }
}

#[test]
fn excoriate_only_exiles_a_creature_still_tapped_at_resolution() {
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, "Excoriate", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card });
    g.state.objects[victim as usize].tapped = true;
    cast(&mut g, card, Some(Target::Card(victim)));
    let mut saved = g.clone();
    act(&mut saved, Action::Pass);
    let trick = put(&mut saved, Q, "Crypsis", Zone::Hand);
    cast(&mut saved, trick, Some(Target::Card(victim)));
    settle(&mut saved);
    assert!(saved.on_battlefield(victim) && !saved.object_view(victim).tapped);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
}

#[test]
fn crypsis_uses_current_control_including_creature_sources_in_the_graveyard() {
    let mut g = scenario(P);
    let subject = put(&mut g, P, "Aegis Turtle", Zone::Battlefield);
    let hostile = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let trick = put(&mut g, P, "Crypsis", Zone::Hand);
    cast(&mut g, trick, Some(Target::Card(subject)));
    settle(&mut g);
    let mut combat = g.clone();
    combat.state.step = Step::Attackers;
    combat.state.pending = Pending::Attackers;
    act(&mut combat, Action::Attack { card: subject });
    act(&mut combat, Action::FinishAttackers);
    passes(&mut combat);
    reject(
        &mut combat,
        Action::Block {
            attacker: subject,
            blocker: hostile,
        },
    );
    for stolen in [false, true] {
        let mut child = g.clone();
        if stolen {
            child.change_controller(child.object_ref(subject), Q);
        }
        let card = put(&mut child, Q, "Jund Sojourners", Zone::Hand);
        act(&mut child, Action::Pass);
        act(
            &mut child,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut child);
        assert_eq!(child.object_view(card).zone, Zone::Graveyard);
        if stolen {
            crate::forks::aim(&mut child, Target::Card(subject));
            passes(&mut child);
            branch(&mut child, Action::ChooseOptional { accept: true });
            settle(&mut child);
            assert_eq!(child.object_view(subject).damage, 1);
        } else {
            reject(&mut child, target(subject));
            child.apply_damage_batch(&[DamageEvent {
                source: child.damage_source(card),
                target: Target::Card(subject),
                amount: 1,
                combat: false,
                preventable: true,
            }]);
            child.advance_replacements(true);
            assert_eq!(child.object_view(subject).damage, 0);
        }
    }
}
