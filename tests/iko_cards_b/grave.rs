use crate::flows::{announce_activation, apply_raw_and_index, choose_targets, resolve};
use crate::{cast_named, entry_mode, passes, play, support::*};
use rustmage_core::{cards::*, engine::*};

fn pick(g: &Game, id: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(id),
    }
}

#[test]
fn call_accepts_zero_or_two_targets_with_total_three_and_assigns_counters_in_order() {
    let p = Player::P0;
    let mut g = scenario(p);
    let small = put(&mut g, p, "Serrated Scorpion", Zone::Graveyard);
    let two = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let three = put(&mut g, p, "Frenzied Raptor", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    let outside = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let card = put(&mut g, p, "Call of the Death-Dweller", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    let mut zero = g.clone();
    act(&mut zero, Action::FinishTargets);
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.object_view(small).zone, Zone::Graveyard);
    assert!(zero.object_view(outside).counters.is_empty());
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    for invalid in [small, three, foreign] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    choose_targets(&mut g, &[Target::Card(two)]);
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(small, Zone::Exile);
    stale.move_object(small, Zone::Battlefield);
    passes(&mut stale);
    let illegal = pick(&stale, small);
    reject(&mut stale, illegal);
    for _ in 0..2 {
        let valid = pick(&stale, two);
        act(&mut stale, valid);
    }
    settle(&mut stale);
    let both = Counters::of(CounterKind::Menace, 1).with(CounterKind::Deathtouch, 1);
    assert_eq!(stale.object_view(two).counters, both);
    assert!(stale.object_view(small).counters.is_empty());
    passes(&mut g);
    for returned in [small, two] {
        assert_eq!(g.object_view(returned).zone, Zone::Battlefield);
        assert!(g.object_view(returned).counters.is_empty());
    }
    let illegal = pick(&g, outside);
    reject(&mut g, illegal);
    reject(&mut g, Action::FinishEffectChoice);
    let first = pick(&g, small);
    apply_raw_and_index(&mut g, first);
    assert_eq!(
        g.object_view(small).counters,
        Counters::of(CounterKind::Deathtouch, 1)
    );
    reject(&mut g, Action::FinishEffectChoice);
    let mut together = g.clone();
    let repeat = pick(&together, small);
    act(&mut together, repeat);
    settle(&mut together);
    assert_eq!(together.object_view(small).counters, both);
    assert!(together.object_view(two).counters.is_empty());
    let split = pick(&g, two);
    act(&mut g, split);
    settle(&mut g);
    assert_eq!(
        g.object_view(small).counters,
        Counters::of(CounterKind::Deathtouch, 1)
    );
    assert_eq!(
        g.object_view(two).counters,
        Counters::of(CounterKind::Menace, 1)
    );
}

#[test]
fn unbreakable_bond_adds_lifelink_alongside_the_returned_creatures_own_entry_choice() {
    let p = Player::P1;
    let mut g = scenario(p);
    let chosen = put(&mut g, p, "Boot Nipper", Zone::Graveyard);
    let enemy = put(&mut g, p.other(), "Frenzied Raptor", Zone::Graveyard);
    let sorcery = put(&mut g, p, "Day of Judgment", Zone::Graveyard);
    let card = put(&mut g, p, "Unbreakable Bond", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    for target in [enemy, sorcery] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
    }
    choose_targets(&mut g, &[Target::Card(chosen)]);
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(chosen, Zone::Exile);
    stale.move_object(chosen, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(chosen).zone, Zone::Graveyard);
    passes(&mut g);
    for (i, counters) in [
        Counters::of(CounterKind::Lifelink, 1).with(CounterKind::Deathtouch, 1),
        Counters::of(CounterKind::Lifelink, 2),
    ]
    .into_iter()
    .enumerate()
    {
        let mut branch = g.clone();
        act(&mut branch, entry_mode(i as u16));
        settle(&mut branch);
        assert_eq!(branch.object_view(chosen).zone, Zone::Battlefield);
        assert!(!branch.object_view(chosen).tapped);
        assert_eq!(branch.object_view(chosen).counters, counters);
    }
}

#[test]
fn corpse_churn_mills_only_its_controller_then_offers_old_or_fresh_creatures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let old = put(&mut g, p, "Frenzied Raptor", Zone::Graveyard);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    let deep = put(&mut g, p, "Gloom Pangolin", Zone::Library);
    let fresh = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let spell = put(&mut g, p, "Murder", Zone::Library);
    let land = put(&mut g, p, "Forest", Zone::Library);
    cast_named(&mut g, "Corpse Churn", None);
    passes(&mut g);
    for id in [fresh, spell, land] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.top_library_card(p), Some(deep));
    assert_eq!(g.state.players[0].library.len(), 8);
    for invalid in [spell, land, enemy] {
        let object = g.object_ref(invalid);
        reject(&mut g, Action::SelectGraveyardReturn { object });
    }
    let mut decline = g.clone();
    act(&mut decline, Action::FinishGraveyardReturn);
    settle(&mut decline);
    assert_eq!(decline.hand_count(p), 0);
    for card in [old, fresh] {
        let mut child = g.clone();
        let object = g.object_ref(card);
        apply_raw_and_index(&mut child, Action::SelectGraveyardReturn { object });
        if child
            .legal_actions()
            .contains(&Action::FinishGraveyardReturn)
        {
            act(&mut child, Action::FinishGraveyardReturn);
        }
        settle(&mut child);
        assert_eq!(child.object_view(card).zone, Zone::Hand);
        assert_eq!(child.hand_count(p), 1);
    }
}

#[test]
fn dark_bargain_looks_privately_takes_exactly_two_then_deals_damage() {
    let p = Player::P0;
    let mut g = scenario(p);
    let deeper = put(&mut g, p, "Forest", Zone::Library);
    let first = put(&mut g, p, "Shock", Zone::Library);
    let middle = put(&mut g, p, "Durable Coilbug", Zone::Library);
    let last = put(&mut g, p, "Mountain", Zone::Library);
    put(&mut g, p, "Fiery Emancipation", Zone::Battlefield);
    cast_named(&mut g, "Dark Bargain", None);
    passes(&mut g);
    assert_eq!(g.observe(p).library_selection.unwrap().remaining.len(), 3);
    assert!(g.observe(p.other()).library_selection.is_none());
    assert_eq!(g.state.players[0].life, 20);
    reject(&mut g, Action::SelectLibrary { card: deeper });
    apply_raw_and_index(&mut g, Action::SelectLibrary { card: first });
    reject(&mut g, Action::FinishLibrarySelection);
    act(&mut g, Action::SelectLibrary { card: last });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    assert_eq!(g.object_view(last).zone, Zone::Hand);
    assert_eq!(g.object_view(middle).zone, Zone::Graveyard);
    assert_eq!(g.top_library_card(p), Some(deeper));
    assert_eq!(g.state.players[0].life, 14);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    let other = g.observe(p.other());
    assert!(other.objects.iter().all(|o| o.id != first && o.id != last));
    assert!(
        other
            .objects
            .iter()
            .any(|o| o.id == middle && o.zone == Zone::Graveyard)
    );
    let mut short = scenario(p);
    while short.state.players[0].library.len() > 1 {
        let id = short.top_library_card(p).unwrap();
        short.move_object(id, Zone::Graveyard);
    }
    let only = short.top_library_card(p).unwrap();
    cast_named(&mut short, "Dark Bargain", None);
    passes(&mut short);
    if short
        .legal_actions()
        .contains(&Action::SelectLibrary { card: only })
    {
        act(&mut short, Action::SelectLibrary { card: only });
    }
    if short
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut short, Action::FinishLibrarySelection);
    }
    settle(&mut short);
    assert_eq!(short.object_view(only).zone, Zone::Hand);
    assert_eq!(short.state.players[0].life, 18);
}

#[test]
fn coilbug_recovers_off_turn_only_from_the_graveyard_object_that_paid() {
    let p = Player::P0;
    let mut g = scenario(p.other());
    let bug = put(&mut g, p, "Durable Coilbug", Zone::Battlefield);
    assert_eq!(stats(&g, bug), (2, 2));
    assert!(!g.object_view(bug).tapped);
    act(&mut g, Action::Pass);
    let activate = Action::AnnounceActivate {
        card: bug,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut g, activate.clone());
    g.move_object(bug, Zone::Graveyard);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 5];
    reject(&mut g, activate.clone());
    g.state.players[0].mana = [0, 0, 1, 0, 0, 4];
    act(&mut g, activate);
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut stale = g.clone();
    stale.move_object(bug, Zone::Exile);
    stale.move_object(bug, Zone::Graveyard);
    resolve(&mut stale);
    assert_eq!(stale.object_view(bug).zone, Zone::Graveyard);
    resolve(&mut g);
    assert_eq!(g.object_view(bug).zone, Zone::Hand);
}

#[test]
fn whisper_squad_searches_by_exact_name_and_shuffles_each_time_even_on_a_miss() {
    let p = Player::P1;
    let mut g = scenario(p);
    let squad = play(&mut g, "Whisper Squad", None);
    assert_eq!(stats(&g, squad), (1, 1));
    let wrong = put(&mut g, p, "Nightsquad Commando", Zone::Library);
    let found = put(&mut g, p, "Whisper Squad", Zone::Library);
    g.state.players[1].mana = [0, 0, 2, 0, 0, 2];
    let rng = g.state.rng;
    announce_activation(&mut g, squad, 0);
    pay(&mut g);
    passes(&mut g);
    assert!(g.observe(p).search_choice.is_some());
    assert!(g.observe(p.other()).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: wrong });
    let mut declined = g.clone();
    apply_raw_and_index(&mut declined, Action::FinishSearch);
    settle(&mut declined);
    assert_ne!(declined.state.rng, rng);
    assert_eq!(declined.object_view(found).zone, Zone::Library);
    apply_raw_and_index(&mut g, Action::ChooseSearch { card: found });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_ne!(g.state.rng, rng);
    assert_eq!(g.object_view(found).zone, Zone::Battlefield);
    assert!(g.object_view(found).tapped);
    assert!(!g.object_view(squad).tapped);
    let rng = g.state.rng;
    announce_activation(&mut g, squad, 0);
    pay(&mut g);
    assert_eq!(g.state.players[1].mana, [0; 6]);
    passes(&mut g);
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_ne!(g.state.rng, rng);
}
