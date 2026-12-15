use super::companions::*;
use super::*;

#[test]
fn gyruda_selects_exactly_one_even_creature_across_both_new_mill_batches() {
    let mut g = scenario(P);
    let gyruda = put(&mut g, P, GYRUDA, Zone::Hand);
    let old = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let own = put(&mut g, P, "Fiend Artisan", Zone::Library);
    let odd = put(&mut g, Q, "Aegis Turtle", Zone::Library);
    let other = put(&mut g, Q, "Hill Giant", Zone::Library);
    let spell = put(&mut g, P, "Heartless Act", Zone::Library);
    let counts = g.state.players.each_ref().map(|p| p.library.len());
    cast_hybrid(&mut g, gyruda, [0, 1, 1, 0, 0, 0], 4);
    resolve(&mut g);
    resolve(&mut g);
    assert_eq!(
        g.state.players.each_ref().map(|p| p.library.len()),
        counts.map(|n| n - 4)
    );
    let selection = |state: &Game, id| Action::SelectMilled {
        object: state.object_ref(id),
    };
    let [stale, low, wrong, mine, theirs] =
        [old, odd, spell, own, other].map(|id| selection(&g, id));
    for invalid in [stale, low, wrong, Action::FinishMilledSelection] {
        reject(&mut g, invalid);
    }
    assert!(g.legal_actions().contains(&mine));
    branch(&mut g, theirs);
    settle(&mut g);
    let view = g.object_view(other);
    assert_eq!(
        (view.zone, view.controller, view.owner),
        (Zone::Battlefield, P, Q)
    );
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
}

#[test]
fn jegantha_produces_all_five_colors_together_without_funding_generic_costs() {
    let mut g = scenario(P);
    let elk = put(&mut g, P, JEGANTHA, Zone::Hand);
    cast_hybrid(&mut g, elk, [0, 0, 0, 1, 0, 0], 4);
    settle(&mut g);
    let tap = Action::ActivateMana {
        card: elk,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: [1, 1, 1, 1, 1, 0],
    };
    reject(&mut g, tap.clone());
    g.state.objects[elk as usize].summoning_sick = false;
    let rock = put(&mut g, P, "Indatha Crystal", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: rock });
    branch(&mut g, tap);
    assert_eq!(g.state.players[0].mana, [1, 1, 1, 1, 1, 0]);
    assert!(g.object_view(elk).tapped);
    g.move_object(elk, Zone::Graveyard);
    reject(&mut g, Action::AnnounceCast { card: rock });
    let bear = put(&mut g, P, "Bear Cub", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: bear });
    let turtle = put(&mut g, P, "Aegis Turtle", Zone::Hand);
    cast(&mut g, turtle, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [1, 0, 1, 1, 1, 0]);
}

#[test]
fn kaheera_grants_the_union_once_per_other_creature_even_with_two_matching_subtypes() {
    let mut g = scenario(P);
    let lord = put(&mut g, P, KAHEERA, Zone::Hand);
    let other = put(&mut g, Q, "Fiend Artisan", Zone::Battlefield);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let recipients = [
        "Savannah Lions",
        JEGANTHA,
        "Fiend Artisan",
        "Colossal Dreadmaw",
        KERUGA,
        "Barkform Harvester",
    ]
    .map(|name| put(&mut g, P, name, Zone::Battlefield));
    g.create_sized_token(P, Card::from_catalogue_id(10089), 3);
    let both = g.controlled_token_ids(P).next().unwrap();
    let original = recipients.map(|id| stats(&g, id));
    cast_hybrid(&mut g, lord, [1, 0, 0, 0, 1, 0], 1);
    settle(&mut g);
    assert_eq!(stats(&g, lord), (3, 2));
    assert!(g.keywords(lord).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&g, bear), (2, 2));
    assert_eq!(stats(&g, other), (1, 1));
    for (id, (power, toughness)) in recipients.into_iter().zip(original) {
        assert_eq!(
            stats(&g, id),
            (power + 1, toughness + 1),
            "{:?}",
            g.object_view(id).card
        );
        assert!(g.keywords(id).contains(Keywords::VIGILANCE));
    }
    assert_eq!(stats(&g, both), (4, 4));
    assert!(g.keywords(both).contains(Keywords::VIGILANCE));
    g.move_object(lord, Zone::Hand);
    assert_eq!(stats(&g, both), (3, 3));
    assert!(!g.keywords(both).contains(Keywords::VIGILANCE));
}

#[test]
fn keruga_counts_live_other_permanents_including_noncreatures() {
    let mut g = scenario(P);
    let source = put(&mut g, P, KERUGA, Zone::Hand);
    put(&mut g, P, "Indatha Crystal", Zone::Battlefield);
    let leaving = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    put(&mut g, P, "Bear Cub", Zone::Battlefield);
    cast_hybrid(&mut g, source, [0, 1, 0, 0, 1, 0], 3);
    resolve(&mut g);
    let mut live = g.clone();
    settle(&mut live);
    assert_eq!(live.state.players[0].cards_drawn_this_turn, 2);
    g.move_object(leaving, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn lurrus_permission_is_for_one_low_value_permanent_on_the_controllers_turn() {
    let mut g = scenario(P);
    let cat = put(&mut g, P, LURRUS, Zone::Battlefield);
    let source = g.object_ref(cat);
    let turtle = put(&mut g, P, "Aegis Turtle", Zone::Graveyard);
    let bear = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let replay = |card| Action::AnnounceSourceGraveyard {
        card,
        source,
        play_kind: SourcePlayKind::FilteredGraveyardPlay,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    for (name, owner) in [
        ("Hill Giant", P),
        ("Shock", P),
        ("Forest", P),
        ("Bear Cub", Q),
    ] {
        let invalid = put(&mut g, owner, name, Zone::Graveyard);
        reject(&mut g, replay(invalid));
    }
    let flash = put(&mut g, P, "Spectral Sailor", Zone::Graveyard);
    let mut off = g.clone();
    off.state.active = Q;
    reject(&mut off, replay(flash));
    g.state.players[0].mana = [0, 1, 0, 0, 1, 1];
    branch(&mut g, replay(bear));
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(bear));
    assert_eq!(g.state.players[0].mana, [0, 1, 0, 0, 0, 0]);
    reject(&mut g, replay(turtle));
    g.move_object(cat, Zone::Exile);
    g.move_object(cat, Zone::Battlefield);
    reject(&mut g, replay(turtle));
    assert!(g.keywords(cat).contains(Keywords::LIFELINK));
}
