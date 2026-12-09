//! Named BRO library choices, stack interaction, and blue activated abilities.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};
#[path = "bro_cards_wu_play/mod.rs"]
mod play;
use play::*;
#[test]
fn curate_forging_and_recruitment_use_the_printed_private_look_and_filters() {
    let p = Player::P1;
    for (name, size) in [
        ("Curate", 2),
        ("Forging the Anchor", 5),
        ("Recruitment Officer", 4),
    ] {
        let mut g = scenario(p);
        let miss = put(&mut g, p, "Island", Zone::Library);
        let hit = put(&mut g, p, "Gingerbrute", Zone::Library);
        if name == "Recruitment Officer" {
            let officer = put(&mut g, p, name, Zone::Battlefield);
            activate(&mut g, officer, 0, None);
        } else {
            spell(&mut g, p, name, None);
        }
        if name == "Curate" {
            pause(&mut g, |a| matches!(a, Action::ArrangeLibrary { .. }));
            let v = g.observe(p).library_choice.unwrap();
            assert!(v.surveil);
            assert_eq!(v.remaining.len(), size);
            assert!(g.observe(p.other()).library_choice.is_none());
            act(
                &mut g,
                Action::ArrangeLibrary {
                    card: miss,
                    destination: LibraryDestination::Graveyard,
                },
            );
            finish(&mut g);
            assert_eq!(g.object_view(miss).zone, Zone::Graveyard);
        } else {
            pause(&mut g, |a| matches!(a, Action::SelectLibrary { .. }));
            assert_eq!(
                g.observe(p).library_selection.unwrap().remaining.len(),
                size
            );
            assert!(g.observe(p.other()).library_selection.is_none());
            reject(&mut g, Action::SelectLibrary { card: miss });
            act(&mut g, Action::SelectLibrary { card: hit });
            finish(&mut g);
        }
        assert_eq!(g.object_view(hit).zone, Zone::Hand);
    }
}
#[test]
fn flow_lesson_savant_and_second_card_creatures_process_each_actual_draw() {
    let p = Player::P0;
    for (name, draw, discards) in [
        ("Flow of Knowledge", 2, 2),
        ("Stern Lesson", 2, 1),
        ("Third Path Savant", 2, 0),
    ] {
        let mut g = scenario(p);
        let adept = put(&mut g, p, "Lat-Nam Adept", Zone::Battlefield);
        let mechanic = put(&mut g, p, "Thopter Mechanic", Zone::Battlefield);
        put(&mut g, p, "Island", Zone::Battlefield);
        put(&mut g, p, "Island", Zone::Battlefield);
        if name == "Third Path Savant" {
            let s = put(&mut g, p, name, Zone::Battlefield);
            activate(&mut g, s, 0, None);
        } else {
            spell(&mut g, p, name, None);
        }
        for _ in 0..discards {
            pause(&mut g, |a| matches!(a, Action::Discard { .. }));
            choose(&mut g, |a| matches!(a, Action::Discard { .. }));
        }
        finish(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, draw);
        assert_eq!(g.counter_count(adept, CounterKind::PlusOne), 1);
        assert_eq!(g.counter_count(mechanic, CounterKind::PlusOne), 1);
        assert_eq!(tokens(&g, 6972).len(), usize::from(name == "Stern Lesson"));
        g.move_object(mechanic, Zone::Graveyard);
        g.prepare_triggers();
        finish(&mut g);
        let thopters = tokens(&g, 5266);
        assert_eq!(thopters.len(), 1);
        assert!(g.keywords(thopters[0]).contains(Keywords::FLYING));
    }
}
#[test]
fn splitting_and_urza_count_the_correct_artifact_and_pay_costs_before_drawing() {
    let p = Player::P0;
    for (name, draw) in [("The Irencrag", 1), ("Short Bow", 0)] {
        let mut g = scenario(p);
        let gear = put(&mut g, p, name, Zone::Battlefield);
        let split = put(&mut g, p, "Splitting the Powerstone", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: split });
        additional(&mut g, gear);
        finish_payment(&mut g);
        assert_eq!(g.object_view(gear).zone, Zone::Graveyard);
        finish(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, draw);
        let stones = tokens(&g, 6972);
        assert_eq!(stones.len(), 2);
        assert!(stones.iter().all(|&id| g.object_view(id).tapped));
    }
    let mut g = scenario(p);
    let urza = put(&mut g, p, "Urza, Powerstone Prodigy", Zone::Battlefield);
    for new in [true, false] {
        let relic = put(&mut g, p, "Short Bow", Zone::Hand);
        g.state.objects[urza as usize].tapped = false;
        activate(&mut g, urza, 0, None);
        pause(&mut g, |a| matches!(a, Action::Discard { .. }));
        act(&mut g, Action::Discard { card: relic });
        finish(&mut g);
        assert_eq!(tokens(&g, 6972).len(), 1);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            if new { 1 } else { 2 }
        );
    }
}
#[test]
fn drafna_copies_own_artifact_spell_and_returns_only_controlled_artifacts() {
    let p = Player::P1;
    let mut g = scenario(p);
    let d = put(&mut g, p, "Drafna, Founder of Lat-Nam", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let own = put(&mut g, p, "Short Bow", Zone::Battlefield);
    act(&mut g, activation(d, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    finish_payment(&mut g);
    finish(&mut g);
    assert_eq!(g.object_view(own).zone, Zone::Hand);
    cast(&mut g, own, None);
    activate(&mut g, d, 1, Some(Target::Spell(own)));
    finish(&mut g);
    assert_eq!(tokens(&g, 3847).len(), 1);
}
#[test]
fn desynchronize_cooldown_subjugation_and_cadence_change_the_selected_object() {
    let p = Player::P0;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    spell(&mut g, p, "Desynchronize", Some(Target::Card(enemy)));
    pause(&mut g, |a| {
        matches!(a, Action::ChooseLibraryDestination { .. })
    });
    assert_eq!(g.actor(), Some(p.other()));
    let o = g.object_ref(enemy);
    act(
        &mut g,
        Action::ChooseLibraryDestination {
            object: o,
            destination: LibraryDestination::Bottom,
        },
    );
    finish(&mut g);
    assert_eq!(
        g.state.players[p.other().index()].library.first(),
        Some(&enemy)
    );
    let relic = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let creature = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let cool = put(&mut g, p, "Involuntary Cooldown", Zone::Hand);
    announce(&mut g, cool, &[Target::Card(relic), Target::Card(creature)]);
    finish(&mut g);
    for id in [relic, creature] {
        assert!(g.object_view(id).tapped);
        assert_eq!(g.counter_count(id, CounterKind::Stun), 2);
    }
    let aura = spell(
        &mut g,
        p,
        "Weakstone's Subjugation",
        Some(Target::Card(relic)),
    );
    pause(&mut g, |a| matches!(a, Action::DeclineResolutionMana));
    act(&mut g, Action::DeclineResolutionMana);
    finish(&mut g);
    g.state.objects[relic as usize].counters.stun = 0;
    upkeep(&mut g, Step::Untap);
    assert!(g.object_view(relic).tapped);
    assert_eq!(g.object_view(aura).zone, Zone::Battlefield);
    g.state.active = p;
    g.state.priority = p;
    g.state.step = Step::Main1;
    replenish(&mut g, p);
    let keeper = put(&mut g, p, "Keeper of the Cadence", Zone::Battlefield);
    let grave = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    activate(&mut g, keeper, 0, Some(Target::Card(grave)));
    finish(&mut g);
    assert_eq!(
        g.state.players[p.other().index()].library.first(),
        Some(&grave)
    );
}
#[test]
fn machine_over_matter_gets_the_reduction_only_for_an_artifact_creature() {
    let p = Player::P1;
    let mut g = scenario(p);
    let gear = put(&mut g, p, "Short Bow", Zone::Battlefield);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, p, "Machine Over Matter", Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut g, Action::AnnounceCast { card: spell });
    put(&mut g, p, "Gingerbrute", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Card(gear)));
    finish(&mut g);
    assert_eq!(g.object_view(gear).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}
#[test]
fn scatter_ray_taxes_its_controller_and_rebuff_targets_stack_or_up_to_two_creatures() {
    let p = Player::P0;
    for name in ["Scatter Ray", "Urza's Rebuff"] {
        let mut g = scenario(p);
        let threat = spell(&mut g, p, "Short Bow", None);
        act(&mut g, Action::Pass);
        if name == "Scatter Ray" {
            spell(&mut g, p.other(), name, Some(Target::Spell(threat)));
            pause(&mut g, |a| matches!(a, Action::DeclineResolutionMana));
            let mut paid = g.clone();
            choose(&mut paid, |a| matches!(a, Action::PayResolutionMana { .. }));
            finish(&mut paid);
            assert_eq!(paid.object_view(threat).zone, Zone::Battlefield);
            act(&mut g, Action::DeclineResolutionMana);
        } else {
            mode(&mut g, p.other(), name, 0, &[Target::Spell(threat)]);
        }
        finish(&mut g);
        assert_eq!(g.object_view(threat).zone, Zone::Graveyard);
    }
    let mut g = scenario(p);
    let a = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    mode(
        &mut g,
        p,
        "Urza's Rebuff",
        1,
        &[Target::Card(a), Target::Card(b)],
    );
    finish(&mut g);
    assert!(g.object_view(a).tapped && g.object_view(b).tapped);
}
#[test]
fn hurkyls_meditation_returns_nonlands_and_ends_the_turn_with_pending_spell_exiled() {
    let p = Player::P0;
    let mut g = scenario(p);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Island", Zone::Battlefield);
    let spell_id = spell(&mut g, p, "Short Bow", None);
    let h = spell(&mut g, p, "Hurkyl's Final Meditation", None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for id in [spell_id, h] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    for id in [creature, enemy] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    assert!(g.state.stack.is_empty());
}
#[test]
fn surge_engine_keeps_blue_and_unblockability_and_allows_only_one_draw_activation() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Surge Engine", Zone::Battlefield);
    reject(&mut g, activation(id, 1));
    reject(&mut g, activation(id, 2));
    activate(&mut g, id, 0, None);
    finish(&mut g);
    assert!(g.keywords(id).contains(Keywords::CANT_BE_BLOCKED));
    assert!(!g.keywords(id).contains(Keywords::DEFENDER));
    activate(&mut g, id, 1, None);
    finish(&mut g);
    assert_eq!(stats(&g, id), (5, 4));
    assert_eq!(g.object_view(id).colors, 2);
    activate(&mut g, id, 2, None);
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 3);
    reject(&mut g, activation(id, 2));
}
#[test]
fn unearthed_mindbreaker_mills_half_rounded_up() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p.other(), "Forest", Zone::Library);
    let m = put(&mut g, p, "Terisian Mindbreaker", Zone::Graveyard);
    activate(&mut g, m, 0, None);
    finish(&mut g);
    attack(&mut g, m);
    finish(&mut g);
    assert_eq!(g.state.players[p.other().index()].library.len(), 4);
}

#[test]
fn defabricate_separates_countered_artifacts_from_independent_abilities() {
    let p = Player::P1;
    for name in ["Short Bow", "Mightstone's Animation"] {
        let mut g = scenario(p);
        let target = put(&mut g, p, "Short Bow", Zone::Battlefield);
        let spell_id = spell(
            &mut g,
            p,
            name,
            if name == "Short Bow" {
                None
            } else {
                Some(Target::Card(target))
            },
        );
        act(&mut g, Action::Pass);
        mode(
            &mut g,
            p.other(),
            "Defabricate",
            0,
            &[Target::Spell(spell_id)],
        );
        finish(&mut g);
        assert_eq!(g.object_view(spell_id).zone, Zone::Exile);
        assert!(g.state.exile_permissions.is_empty());
    }
    let mut g = scenario(p);
    let source = put(&mut g, p, "Third Path Savant", Zone::Battlefield);
    activate(&mut g, source, 0, None);
    let ability_id = g.state.stack.last().unwrap().id;
    act(&mut g, Action::Pass);
    mode(
        &mut g,
        p.other(),
        "Defabricate",
        1,
        &[Target::Stack(ability_id)],
    );
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(g.object_view(source).zone, Zone::Battlefield);
    let mut g = scenario(p);
    let body = spell(&mut g, p, "Grizzly Bears", None);
    act(&mut g, Action::Pass);
    let answer = put(&mut g, p.other(), "Defabricate", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: answer });
    finish(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Battlefield);
}
