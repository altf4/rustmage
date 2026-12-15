//! Printed behavior for the 27 Ikoria identities already owned by other sets.
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[path = "support/iko.rs"]
mod iko;
#[path = "support/iko_mana.rs"]
mod iko_mana;
mod support;

use iko::{aim, branch};
use support::*;

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn attack(g: &mut Game, attacker: CardId) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card: attacker });
    act(g, Action::FinishAttackers);
    resolve(g);
}

#[test]
fn the_ten_life_lands_enter_tapped_then_offer_exactly_the_printed_pair() {
    for (name, colors) in [
        ("Bloodfell Caves", [2, 3]),
        ("Blossoming Sands", [0, 4]),
        ("Dismal Backwater", [1, 2]),
        ("Jungle Hollow", [2, 4]),
        ("Rugged Highlands", [3, 4]),
        ("Scoured Barrens", [0, 2]),
        ("Swiftwater Cliffs", [1, 3]),
        ("Thornwood Falls", [1, 4]),
        ("Tranquil Cove", [0, 1]),
        ("Wind-Scarred Crag", [0, 3]),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        branch(&mut g, Action::PlayLand { card });
        assert!(g.object_view(card).tapped);
        assert_eq!(g.state.players[0].life, 20);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        assert_eq!(g.state.players[0].life, 21);
        assert_eq!(g.state.players[1].life, 20);
        iko_mana::assert_colors(&mut g, card, &colors);
    }
}

#[test]
fn each_basic_plays_untapped_and_wilds_can_find_it_but_not_a_triome_of_the_same_type() {
    for (index, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .enumerate()
    {
        let mut g = scenario(P);
        let basic = put(&mut g, P, name, Zone::Hand);
        act(&mut g, Action::PlayLand { card: basic });
        assert!(!g.object_view(basic).tapped);
        assert!(g.object_view(basic).has_subtype(name));
        iko_mana::assert_colors(&mut g, basic, &[index]);

        let mut g = scenario(P);
        let land = put(&mut g, P, "Evolving Wilds", Zone::Hand);
        let basic = put(&mut g, P, name, Zone::Library);
        let nonbasic = put(
            &mut g,
            P,
            if [1, 3].contains(&index) {
                "Ketria Triome"
            } else {
                "Indatha Triome"
            },
            Zone::Library,
        );
        act(&mut g, Action::PlayLand { card: land });
        act(
            &mut g,
            Action::AnnounceActivate {
                card: land,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Graveyard);
        resolve(&mut g);
        assert!(g.observe(Q).search_choice.is_none());
        assert!(
            g.observe(Q)
                .objects
                .iter()
                .all(|o| o.id != basic && o.id != nonbasic)
        );
        reject(&mut g, Action::ChooseSearch { card: nonbasic });
        let mut none = g.clone();
        act(&mut none, Action::FinishSearch);
        settle(&mut none);
        assert_eq!(none.object_view(basic).zone, Zone::Library);
        branch(&mut g, Action::ChooseSearch { card: basic });
        if g.legal_actions().contains(&Action::FinishSearch) {
            act(&mut g, Action::FinishSearch);
        }
        settle(&mut g);
        assert!(g.on_battlefield(basic) && g.object_view(basic).tapped);
        assert_eq!(g.object_view(nonbasic).zone, Zone::Library);
    }
}

#[test]
fn pacifism_blocks_both_combat_roles_and_falls_off_a_departing_creature() {
    let mut g = scenario(P);
    let body = put(&mut g, P, "Thieving Otter", Zone::Battlefield);
    let other = put(&mut g, Q, "Thieving Otter", Zone::Battlefield);
    let aura = put(&mut g, P, "Pacifism", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(body)));
    settle(&mut g);
    let mut mine = g.clone();
    mine.state.step = Step::Attackers;
    mine.state.pending = Pending::Attackers;
    reject(&mut mine, Action::Attack { card: body });
    g.state.active = Q;
    g.state.priority = Q;
    attack(&mut g, other);
    reject(
        &mut g,
        Action::Block {
            attacker: other,
            blocker: body,
        },
    );
    act(&mut g, Action::FinishBlockers);
    resolve(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 18);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
    g.move_object(body, Zone::Hand);
    g.state_based_actions();
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn sphere_flashes_onto_the_turtle_and_stops_each_untap_only_while_attached() {
    let mut g = scenario(Q);
    let turtle = put(&mut g, Q, "Aegis Turtle", Zone::Hand);
    g.state.players[1].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut g, turtle, None);
    settle(&mut g);
    assert_eq!(stats(&g, turtle), (0, 5));
    assert!(g.object_view(turtle).has_subtype("Turtle"));
    assert_eq!(g.keywords(turtle), Keywords::NONE);
    let aura = put(&mut g, P, "Capture Sphere", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, aura, Some(Target::Card(turtle)));
    resolve(&mut g);
    assert!(!g.object_view(turtle).tapped);
    settle(&mut g);
    for _ in 0..2 {
        assert!(!g.untap_active_player());
        assert!(g.object_view(turtle).tapped);
    }
    g.move_object(aura, Zone::Exile);
    assert!(!g.untap_active_player());
    assert!(!g.object_view(turtle).tapped);
}

#[test]
fn colossification_and_dead_weight_modify_the_same_body_at_once_and_the_tap_is_a_trigger() {
    let mut g = scenario(P);
    let otter = put(&mut g, P, "Thieving Otter", Zone::Battlefield);
    let big = put(&mut g, P, "Colossification", Zone::Hand);
    cast(&mut g, big, Some(Target::Card(otter)));
    resolve(&mut g);
    assert_eq!(stats(&g, otter), (22, 22));
    assert!(!g.object_view(otter).tapped);
    settle(&mut g);
    assert!(g.object_view(otter).tapped);
    let small = put(&mut g, P, "Dead Weight", Zone::Hand);
    cast(&mut g, small, Some(Target::Card(otter)));
    settle(&mut g);
    assert_eq!(stats(&g, otter), (20, 20));
    g.move_object(big, Zone::Exile);
    g.state_based_actions();
    assert_eq!(g.object_view(otter).zone, Zone::Graveyard);
    assert_eq!(g.object_view(small).zone, Zone::Graveyard);
}

#[test]
fn otter_rewards_noncombat_damage_to_a_foe_but_never_to_its_controller() {
    let mut g = scenario(P);
    let otter = put(&mut g, P, "Thieving Otter", Zone::Hand);
    cast(&mut g, otter, None);
    settle(&mut g);
    for (player, count) in [(P, 0), (Q, 1), (Q, 2)] {
        g.apply_damage_batch(&[DamageEvent {
            source: g.damage_source(otter),
            target: Target::Player(player),
            amount: 2,
            combat: false,
            preventable: true,
        }]);
        assert!(!g.advance_replacements(false));
        g.state_based_actions();
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, count);
    }
}

#[test]
fn shark_and_scatter_distinguish_creatures_artifacts_and_other_spells() {
    for (name, creature) in [("Aegis Turtle", true), ("Indatha Crystal", false)] {
        let mut g = scenario(P);
        let target = put(&mut g, P, name, Zone::Hand);
        let other = put(&mut g, P, "Heartless Act", Zone::Hand);
        let victim = put(&mut g, P, "Thieving Otter", Zone::Battlefield);
        let shark = put(&mut g, Q, "Voracious Greatshark", Zone::Hand);
        let scatter = put(&mut g, Q, "Essence Scatter", Zone::Hand);
        cast(&mut g, target, None);
        let mut counter = g.clone();
        act(&mut counter, Action::Pass);
        if creature {
            cast(&mut counter, scatter, Some(Target::Spell(target)));
            settle(&mut counter);
            assert_eq!(counter.object_view(target).zone, Zone::Graveyard);
        } else {
            reject(&mut counter, Action::AnnounceCast { card: scatter });
        }
        // Leave an additional, illegal instant on the stack for the entry target.
        act(&mut g, Action::AnnounceCast { card: other });
        act(&mut g, Action::ChooseMode { mode: 0 });
        aim(&mut g, Target::Card(victim));
        pay(&mut g);
        act(&mut g, Action::Pass);
        cast(&mut g, shark, None);
        resolve(&mut g);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Spell(other),
            },
        );
        aim(&mut g, Target::Spell(target));
        settle(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Graveyard);
        assert_eq!(stats(&g, shark), (5, 4));
        assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    }
}

#[test]
fn heartless_act_rechecks_a_new_keyword_counter_and_removes_zero_to_three_in_any_mix() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Heartless Act", Zone::Hand);
    let marked = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let clean = put(&mut g, Q, "Thieving Otter", Zone::Battlefield);
    for kind in [
        CounterKind::Vigilance,
        CounterKind::Menace,
        CounterKind::Flying,
        CounterKind::PlusOne,
    ] {
        g.add_counter(marked, kind, 1);
    }
    act(&mut g, Action::AnnounceCast { card: spell });
    let mut destroy = g.clone();
    act(&mut destroy, Action::ChooseMode { mode: 0 });
    reject(
        &mut destroy,
        Action::ChooseTarget {
            target: Target::Card(marked),
        },
    );
    aim(&mut destroy, Target::Card(clean));
    pay(&mut destroy);
    let mut gained = destroy.clone();
    gained.add_counter(clean, CounterKind::Vigilance, 1);
    settle(&mut gained);
    assert!(gained.on_battlefield(clean));
    settle(&mut destroy);
    assert_eq!(destroy.object_view(clean).zone, Zone::Graveyard);

    act(&mut g, Action::ChooseMode { mode: 1 });
    aim(&mut g, Target::Card(marked));
    pay(&mut g);
    resolve(&mut g);
    for (number, kind) in [
        CounterKind::Flying,
        CounterKind::PlusOne,
        CounterKind::Menace,
    ]
    .into_iter()
    .enumerate()
    {
        let mut done = g.clone();
        act(&mut done, Action::FinishTargetCounterRemoval);
        settle(&mut done);
        assert_eq!(
            done.object_view(marked).counters.total(),
            4 - number as u128
        );
        branch(&mut g, Action::SelectTargetCounter { counter: kind });
    }
    if g.legal_actions()
        .contains(&Action::FinishTargetCounterRemoval)
    {
        act(&mut g, Action::FinishTargetCounterRemoval);
    }
    settle(&mut g);
    assert_eq!(g.counter_count(marked, CounterKind::Vigilance), 1);
    assert_eq!(g.object_view(marked).counters.total(), 1);
    assert!(!g.keywords(marked).contains(Keywords::FLYING));
}

#[test]
fn rockslide_recounts_controlled_lands_and_plummet_rechecks_live_flying() {
    let mut g = scenario(P);
    let turtle = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    put(&mut g, Q, "Mountain", Zone::Battlefield);
    put(&mut g, P, "Forest", Zone::Battlefield);
    let departing = put(&mut g, P, "Ketria Triome", Zone::Battlefield);
    let fall = put(&mut g, P, "Rumbling Rockslide", Zone::Hand);
    cast(&mut g, fall, Some(Target::Card(turtle)));
    g.move_object(departing, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(turtle).damage, 1);
    let plummet = put(&mut g, P, "Plummet", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: plummet });
    g.add_counter(turtle, CounterKind::Flying, 1);
    cast(&mut g, plummet, Some(Target::Card(turtle)));
    let mut lost = g.clone();
    lost.remove_all_counters(turtle);
    settle(&mut lost);
    assert!(lost.on_battlefield(turtle));
    settle(&mut g);
    assert_eq!(g.object_view(turtle).zone, Zone::Graveyard);
}
