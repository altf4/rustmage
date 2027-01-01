//! Matching colored symbols, sacrifice values and shuffling for the owner.
use crate::{bng_green_inspired_cards::*, forks::*, support::*};
use rustmage::PaidCastOrigin;
use rustmage_core::{cards::*, engine::*};

#[test]
fn ragemongers_stack_for_matching_symbols_and_never_pay_generic_costs() {
    for (name, n, mana) in [
        ("Ragemonger", 1, [0, 0, 0, 0, 0, 1]),
        ("Borderland Minotaur", 1, [0, 0, 0, 1, 0, 2]),
        ("Borderland Minotaur", 2, [0, 0, 0, 0, 0, 2]),
        ("Canyon Minotaur", 3, [0, 0, 0, 0, 0, 3]),
        ("Changeling Outcast", 1, [0; 6]),
        ("Universal Automaton", 2, [0, 0, 0, 0, 0, 1]),
        ("Hill Giant", 2, [0, 0, 0, 1, 0, 3]),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        put(&mut g, Q, "Ragemonger", Zone::Battlefield);
        for _ in 0..n {
            put(&mut g, P, "Ragemonger", Zone::Battlefield);
        }
        g.state.players[0].mana = mana;
        for (index, amount) in mana.into_iter().enumerate() {
            if amount > 0 {
                let mut short = g.clone();
                short.state.players[0].mana[index] -= 1;
                reject(&mut short, Action::AnnounceCast { card });
            }
        }
        branch(&mut g, Action::AnnounceCast { card });
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6], "{name}");
        settle(&mut g);
        assert!(g.on_battlefield(card));
    }
}

#[test]
fn ragemonger_discounts_the_chosen_hybrid_half_and_dash_after_type_grants() {
    let mut g = scenario(P);
    put(&mut g, P, "Ragemonger", Zone::Battlefield);
    let card = put(&mut g, P, "Footlight Fiend", Zone::Hand);
    let scout = put(&mut g, P, "Mardu Scout", Zone::Hand);
    let dash = Action::AnnounceDash {
        object: g.object_ref(scout),
        face: CastFace::Normal,
        origin: PaidCastOrigin::Ordinary,
        flash_surcharge: false,
    };
    g.state.players[0].mana = [0; 6];
    reject(&mut g, Action::AnnounceCast { card });
    g.state.players[0].mana[5] = 1;
    reject(&mut g, dash.clone());
    put(&mut g, P, "Maskwood Nexus", Zone::Battlefield);
    let mut announced = g.clone();
    announced.state.players[0].mana = [0; 6];
    branch(&mut announced, Action::AnnounceCast { card });
    let choices = announced.observe(P).cost_choices;
    for color in [ManaCost::BLACK, ManaCost::RED] {
        let mut hybrid = announced.clone();
        let cost = choices
            .iter()
            .find(|option| option.cost == color)
            .unwrap()
            .index;
        branch(&mut hybrid, Action::ChooseSpellCost { cost });
        pay(&mut hybrid);
        settle(&mut hybrid);
        assert!(hybrid.object_view(card).has_subtype("Minotaur"));
    }
    reject(&mut g, Action::AnnounceCast { card: scout });
    branch(&mut g, dash);
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    assert!(g.keywords(scout).contains(Keywords::HASTE));
}

#[test]
fn scourge_spends_another_creature_before_using_its_last_toughness() {
    let mut g = scenario(P);
    let source = play(&mut g, P, "Scourge of Skola Vale", None);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 2);
    assert!(g.keywords(source).contains(Keywords::TRAMPLE));
    let donor = put(&mut g, P, "Aegis Turtle", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    reject(&mut g, activate(source, 0));
    g.state.objects[source as usize].summoning_sick = false;
    play(&mut g, P, "Giant Growth", Some(donor));
    assert_eq!(stats(&g, donor), (3, 8));
    branch(&mut g, activate(source, 0));
    for id in [source, enemy] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(donor);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    assert_eq!(g.object_view(donor).zone, Zone::Graveyard);
    assert!(g.object_view(source).tapped);
    assert_eq!(stats(&g, source), (2, 2));
    let mut stale = g.clone();
    stale.move_object(source, Zone::Exile);
    stale.move_object(source, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stats(&stale, source), (2, 2));
    g.move_object(donor, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(stats(&g, donor), (0, 5));
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 10);
}

#[test]
fn spider_counts_creature_cards_once_at_resolution_and_resets_each_turn() {
    let mut g = scenario(P);
    let spider = play(&mut g, P, "Graverobber Spider", None);
    assert!(g.keywords(spider).contains(Keywords::REACH));
    let first = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    put(&mut g, P, "Swamp", Zone::Graveyard);
    put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let second = put(&mut g, P, "Nyxborn Wolf", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut g, activate(spider, 0));
    g.state.players[0].mana = [0, 0, 1, 0, 0, 3];
    branch(&mut g, activate(spider, 0));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    g.state.players[0].mana = [0, 0, 1, 0, 0, 3];
    reject(&mut g, activate(spider, 0));
    g.move_object(second, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, spider), (4, 6));
    g.move_object(first, Zone::Exile);
    assert_eq!(stats(&g, spider), (4, 6));
    reject(&mut g, activate(spider, 0));
    g.state.step = Step::End;
    passes(&mut g);
    assert_eq!(g.state.active, Q);
    assert_eq!(stats(&g, spider), (2, 4));
    g.state.players[0].mana = [0, 0, 1, 0, 0, 3];
    act(&mut g, Action::Pass);
    branch(&mut g, activate(spider, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, spider), (3, 5));
}

#[test]
fn unravel_shuffles_the_owners_library_even_for_a_token_but_not_a_stale_target() {
    for token in [false, true] {
        let mut g = scenario(P);
        let victim = if token {
            let centaur = Card::from_name("@token/bng-centaur").unwrap();
            g.create_tokens(Q, centaur, 1, false);
            tokens(&g)[0]
        } else {
            put(&mut g, Q, "Ornithopter", Zone::Battlefield)
        };
        let wrong = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let card = put(&mut g, P, "Unravel the Aether", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        reject(&mut g, target(wrong));
        aim(&mut g, Target::Card(victim));
        pay(&mut g);
        let before = g.state.rng.0;
        let ours = g.state.players[0].library.clone();
        let theirs = g.state.players[1].library.clone();
        let mut stale = g.clone();
        stale.move_object(victim, Zone::Exile);
        if !token {
            stale.move_object(victim, Zone::Battlefield);
        }
        settle(&mut stale);
        assert_eq!(stale.state.rng.0, before);
        assert_eq!(stale.state.players[1].library, theirs);
        g.change_controller(g.object_ref(victim), P);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_ne!(g.state.rng.0, before);
        assert_eq!(g.state.players[0].library, ours);
        assert_ne!(g.state.players[1].library, theirs);
        assert_eq!(g.state.players[1].library.len(), if token { 8 } else { 9 });
        assert_eq!(g.state.players[1].library.contains(&victim), !token);
        assert!(tokens(&g).is_empty());
    }
}
