//! Control of library casts, hand information, drawn cards and delayed effects.
use crate::{
    flows::{advance, cast_x, start_step},
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{
    cards::{CounterKind, Keywords},
    engine::*,
};

#[test]
fn melek_reveals_the_face_and_copies_only_instants_and_sorceries_cast_from_library() {
    let mut g = scenario(P);
    put(&mut g, P, "Melek, Izzet Paragon", Battlefield);
    let body = put(&mut g, P, "Bear Cub", Library);
    reject(&mut g, Action::AnnounceCast { card: body });
    let draw = put(&mut g, P, "Divination", Library);
    let shock = put(&mut g, P, "Shock", Library);
    let hand = put(&mut g, P, "Shock", Hand);
    let mut normal = g.clone();
    cast(&mut normal, hand, Some(Target::Player(Q)));
    assert_eq!(normal.state.stack.len(), 1);

    assert_eq!(
        g.observe(P).known_library_top[0].unwrap().object,
        g.object_ref(shock)
    );
    let seen = g.observe(Q).known_library_top[0].unwrap();
    assert_eq!(seen.object, RevealedLibraryCard::FACE_ONLY);
    assert_eq!(seen.card.name(), "Shock");
    branch(&mut g, Action::AnnounceCast { card: shock });
    assert!(g.observe(Q).known_library_top[0].is_none());
    aim(&mut g, Target::Player(Q));
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    assert_eq!(
        g.observe(Q).known_library_top[0].unwrap().card.name(),
        "Divination"
    );
    assert_eq!(g.state.stack.len(), 2);
    reject(&mut g, Action::AnnounceCast { card: draw });
    passes(&mut g);
    assert!(g.retarget_view().unwrap().item.is_copy);
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(P),
        },
    );
    branch(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    assert_eq!(g.state.players.each_ref().map(|p| p.life), [18, 18]);
    cast(&mut g, draw, None);
    passes(&mut g);
    assert!(g.state.stack[1].is_copy);
    assert!(g.state.stack[1].targets.is_empty());
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 4);
    assert_eq!(g.object_view(body).zone, Hand);
    assert_eq!(g.state.players[0].instant_sorcery_cast_this_turn, 2);
}

#[test]
fn notion_thief_flashes_in_to_take_both_pilfered_plans_draws_after_the_mill() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Pilfered Plans", Hand);
    let thief = put(&mut g, Q, "Notion Thief", Hand);
    let drawn = ["Island", "Bear Cub"].map(|name| put(&mut g, Q, name, Library));
    let milled = ["Swamp", "Shock"].map(|name| put(&mut g, Q, name, Library));
    cast(&mut g, spell, Some(Target::Player(Q)));
    act(&mut g, Action::Pass);
    cast(&mut g, thief, None);
    passes(&mut g);
    assert!(g.on_battlefield(thief));
    assert!(g.keywords(thief).contains(Keywords::FLASH));
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(
        g.state.players.each_ref().map(|p| p.cards_drawn_this_turn),
        [0, 2]
    );
    for id in milled {
        assert_eq!(g.object_view(id).zone, Graveyard);
    }
    for id in drawn {
        assert!(
            g.observe(Q)
                .objects
                .iter()
                .any(|row| row.id == id && row.zone == Hand)
        );
        assert!(!g.observe(P).objects.iter().any(|row| row.id == id));
    }
    let mut draw = scenario(P);
    put(&mut draw, Q, "Notion Thief", Battlefield);
    start_step(&mut draw, Step::Upkeep);
    passes(&mut draw);
    assert_eq!(draw.state.step, Step::Draw);
    assert_eq!(
        draw.state
            .players
            .each_ref()
            .map(|p| p.cards_drawn_this_turn),
        [1, 0]
    );
    draw.state.players[0].mana = [0, 1, 0, 0, 0, 3];
    let inspiration = put(&mut draw, P, "Inspiration", Hand);
    cast(&mut draw, inspiration, Some(Target::Player(P)));
    settle(&mut draw);
    assert_eq!(
        draw.state
            .players
            .each_ref()
            .map(|p| p.cards_drawn_this_turn),
        [1, 2]
    );
}

#[test]
fn plasm_capture_counts_x_and_waits_for_its_controllers_first_main_phase() {
    let mut g = scenario(Q);
    let spell = put(&mut g, Q, "Dread Summons", Hand);
    let counter = put(&mut g, P, "Plasm Capture", Hand);
    cast_x(&mut g, spell, 3, &[]);
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Spell(spell)));
    let mut stale = g.clone();
    let id = stale.state.stack[0].id;
    assert!(stale.counter_stack_item(id, false));
    settle(&mut stale);
    assert!(stale.observe(P).delayed_steps.is_none());
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Graveyard);
    assert_eq!(g.library_card_count(Q), 8);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert!(g.state.stack.is_empty());
    advance(&mut g, |g| {
        g.state.active == P && g.state.step == Step::Main1
    });
    assert_eq!(g.state.stack.len(), 1);
    passes(&mut g);
    assert_eq!(g.observe(P).mana_combination.unwrap().amount, 5);
    reject(
        &mut g,
        Action::ChooseMana {
            production: [0, 0, 0, 0, 0, 5],
        },
    );
    let production = [1, 1, 0, 1, 2, 0];
    branch(&mut g, Action::ChooseMana { production });
    assert_eq!(g.state.players[0].mana, production);
    assert!(g.observe(P).delayed_steps.is_none());
}

#[test]
fn render_silent_allows_responses_and_land_plays_but_no_further_spells_this_turn() {
    let mut g = scenario(Q);
    let body = put(&mut g, Q, "Bear Cub", Hand);
    let counter = put(&mut g, P, "Render Silent", Hand);
    let instant = put(&mut g, Q, "Shock", Hand);
    let land = put(&mut g, Q, "Forest", Hand);
    cast(&mut g, body, None);
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Spell(body)));
    act(&mut g, Action::Pass);
    let response = put(&mut g, Q, "Shock", Hand);
    cast(&mut g, response, Some(Target::Player(P)));
    for uncounterable in [false, true] {
        let mut play = g.clone();
        if uncounterable {
            let id = play.state.stack[0].id;
            play.mark_spell_uncounterable(id);
        }
        settle(&mut play);
        assert_eq!(play.state.players[0].life, 18);
        assert_eq!(
            play.object_view(body).zone,
            if uncounterable {
                Battlefield
            } else {
                Graveyard
            }
        );
        assert!(!play.casting_prohibited_for(P));
        reject(&mut play, Action::AnnounceCast { card: instant });
        branch(&mut play, Action::PlayLand { card: land });
        assert!(play.on_battlefield(land));
        play.finish_cleanup();
        assert!(!play.casting_prohibited_for(Q));
    }
}

#[test]
fn progenitor_mimic_copies_entry_text_and_only_the_nontoken_repeats_it() {
    let mut g = scenario(P);
    let model = put(&mut g, Q, "Elvish Visionary", Battlefield);
    g.add_counter(model, CounterKind::PlusOne, 3);
    g.state.objects[model as usize].tapped = true;
    let mimic = put(&mut g, P, "Progenitor Mimic", Hand);
    cast(&mut g, mimic, None);
    passes(&mut g);
    let mut declined = g.clone();
    branch(&mut declined, Action::ChooseEntryCopy { object: None });
    settle(&mut declined);
    assert_eq!(declined.object_view(mimic).zone, Graveyard);
    let object = Some(g.object_ref(model));
    branch(&mut g, Action::ChooseEntryCopy { object });
    settle(&mut g);
    assert_eq!(stats(&g, mimic), (1, 1));
    assert!(!g.object_view(mimic).tapped);
    assert_eq!(g.hand_count(P), 1);
    start_step(&mut g, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    let copy = g.object_view(tokens[0]);
    assert_eq!(copy.card, g.object_view(model).card);
    assert_eq!(copy.copied_triggers.unwrap().templates().len(), 1);
    assert_eq!(g.hand_count(P), 2);
    g.move_object(mimic, Hand);
    g.state.turn += 2;
    start_step(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
}

#[test]
fn reap_intellect_exiles_up_to_x_then_searches_each_name_across_three_zones() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Reap Intellect", Hand);
    let first = put(&mut g, Q, "Shock", Hand);
    let second = put(&mut g, Q, "Divination", Hand);
    let land = put(&mut g, Q, "Forest", Hand);
    let extra = put(&mut g, Q, "Shock", Hand);
    let grave = put(&mut g, Q, "Shock", Graveyard);
    let hidden = put(&mut g, Q, "Divination", Library);
    let leave = put(&mut g, Q, "Divination", Library);
    cast_x(&mut g, spell, 2, &[Target::Player(Q)]);
    passes(&mut g);
    assert!(g.observe(P).known_hand.contains(&g.object_ref(land)));
    let pick = |object| Action::SelectResolutionExile { object };
    let illegal = pick(g.object_ref(land));
    reject(&mut g, illegal);
    let before = g.state.rng;
    let mut skip = g.clone();
    branch(&mut skip, Action::FinishEffectChoice);
    assert_eq!(skip.object_view(first).zone, Hand);
    assert_ne!(skip.state.rng, before);
    assert_eq!(skip.state.pending, Pending::Priority);
    for id in [first, second] {
        let choice = pick(g.object_ref(id));
        branch(&mut g, choice);
    }
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Exile);
    }
    assert!(g.observe(Q).effect_choice.is_none());
    assert!(
        g.observe(P)
            .effect_choice
            .unwrap()
            .inspected_cards
            .unwrap()
            .iter()
            .any(|c| c.id == hidden)
    );
    assert!(!g.observe(Q).objects.iter().any(|c| c.id == hidden));
    reject(&mut g, Action::Pass);
    for id in [extra, grave] {
        let choice = pick(g.object_ref(id));
        branch(&mut g, choice);
    }
    branch(&mut g, Action::FinishSearch);
    assert_eq!(g.state.rng, before);
    let choice = pick(g.object_ref(hidden));
    branch(&mut g, choice);
    branch(&mut g, Action::FinishSearch);
    for id in [extra, grave, hidden] {
        assert_eq!(g.object_view(id).zone, Exile);
    }
    assert_eq!(g.object_view(leave).zone, Library);
    assert_ne!(g.state.rng, before);
}

#[test]
fn sin_collector_reveals_the_hand_but_must_take_an_instant_or_sorcery() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Sin Collector", Hand);
    let artifact = put(&mut g, Q, "Candy Trail", Hand);
    let choices = ["Shock", "Divination"].map(|name| put(&mut g, Q, name, Hand));
    cast(&mut g, card, None);
    passes(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(&mut g, Target::Player(Q));
    passes(&mut g);
    assert!(g.observe(P).known_hand.contains(&g.object_ref(artifact)));
    for object in [None, Some(g.object_ref(artifact))] {
        reject(&mut g, Action::ChooseHandCard { object });
    }
    reject(&mut g, Action::Pass);
    for id in choices {
        let mut play = g.clone();
        branch(
            &mut play,
            Action::ChooseHandCard {
                object: Some(g.object_ref(id)),
            },
        );
        assert_eq!(play.object_view(id).zone, Exile);
        assert_eq!(play.hand_count(Q), 2);
    }
}

#[test]
fn sire_discards_both_current_hands_at_either_end_step() {
    for active in [P, Q] {
        let mut g = scenario(active);
        put(&mut g, P, "Sire of Insanity", Battlefield);
        let cards = [P, Q].map(|p| put(&mut g, p, "Bear Cub", Hand));
        let draw = put(&mut g, active, "Inspiration", Hand);
        let extra = g.top_library_card(active).unwrap();
        start_step(&mut g, Step::End);
        assert_eq!(g.state.stack.len(), 1);
        g.state.players[active.index()].mana = [0, 1, 0, 0, 0, 3];
        cast(&mut g, draw, Some(Target::Player(active)));
        passes(&mut g);
        assert_eq!(g.object_view(extra).zone, Hand);
        passes(&mut g);
        for _ in 0..4 {
            assert!(matches!(g.state.pending, Pending::EffectDiscard { .. }));
            choose(&mut g, |action| matches!(action, Action::Discard { .. }));
        }
        settle(&mut g);
        for id in cards.into_iter().chain([extra]) {
            assert_eq!(g.object_view(id).zone, Graveyard);
        }
        assert_eq!([g.hand_count(P), g.hand_count(Q)], [0, 0]);
    }
}

#[test]
fn species_gorger_returns_itself_or_a_borrowed_creature_to_its_owner() {
    let mut g = scenario(P);
    let beast = put(&mut g, P, "Species Gorger", Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Battlefield);
    start_step(&mut g, Step::Upkeep);
    assert!(g.state.stack[0].targets.is_empty());
    g.change_controller(g.object_ref(other), P);
    passes(&mut g);
    reject(&mut g, Action::FinishEffectChoice);
    for (id, owner) in [(beast, P), (other, Q)] {
        let mut play = g.clone();
        branch(
            &mut play,
            Action::ChooseEffectObject {
                object: g.object_ref(id),
            },
        );
        settle(&mut play);
        assert_eq!(play.object_view(id).zone, Hand);
        assert_eq!(play.hand_count(owner), 1);
    }
}
