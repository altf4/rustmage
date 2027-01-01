//! Library evidence, land plays and Kiora's independent loyalty abilities.
use crate::{bng_green_inspired_cards::*, forks::*, support::*};
use rustmage_core::{cards::*, engine::*};

const KIORA: &str = "Kiora, the Crashing Wave";
const COURSER: &str = "Courser of Kruphix";

fn pay_loyalty(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

#[test]
fn courser_hides_the_next_top_until_the_land_entry_choice_and_reveals_each_draw() {
    let mut g = scenario(P);
    let courser = play(&mut g, P, COURSER, None);
    assert_eq!(stats(&g, courser), (2, 4));
    let hidden = put(&mut g, P, "Bear Cub", Zone::Library);
    let draw = put(&mut g, P, "Island", Zone::Library);
    let land = put(&mut g, P, "Temple Garden", Zone::Library);
    let assert_public_top = |g: &Game, id| {
        let own = g.observe(P).known_library_top[0].unwrap();
        let opposing = g.observe(Q).known_library_top[0].unwrap();
        assert_eq!(own.object, g.object_ref(id));
        assert_eq!(opposing.object, RevealedLibraryCard::FACE_ONLY);
        assert_eq!(own.card, g.object_view(id).card);
        assert_eq!(opposing.card, own.card);
    };
    assert_public_top(&g, land);
    let mut wrong = g.clone();
    wrong.state.step = Step::BeginCombat;
    reject(&mut wrong, Action::PlayLand { card: land });
    branch(&mut g, Action::PlayLand { card: land });
    for p in [P, Q] {
        assert_ne!(
            g.observe(p).known_library_top[0].map(|seen| seen.card),
            Some(g.object_view(draw).card)
        );
    }
    branch(&mut g, Action::ChooseEntryLife { pay: false });
    assert!(g.object_view(land).tapped);
    assert_public_top(&g, draw);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
    reject(&mut g, Action::PlayLand { card: draw });
    play(&mut g, P, "Divination", None);
    for id in [hidden, draw] {
        assert!(g.observe(Q).known_hand.contains(&g.object_ref(id)));
    }
    assert_public_top(&g, g.top_library_card(P).unwrap());
    g.move_object(courser, Zone::Exile);
    play(&mut g, P, "Divination", None);
    assert!(g.observe(Q).known_library_top[0].is_none());
}

#[test]
fn kiora_and_explore_add_land_plays_even_if_kiora_leaves_before_the_draw() {
    let mut g = scenario(P);
    put(&mut g, P, COURSER, Zone::Battlefield);
    let kiora = play(&mut g, P, KIORA, None);
    assert_eq!(g.counter_count(kiora, CounterKind::Loyalty), 2);
    let land = put(&mut g, P, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    settle(&mut g);
    let draw = put(&mut g, P, "Shock", Zone::Library);
    reject(&mut g, Action::AnnounceCast { card: draw });
    branch(&mut g, activate(kiora, 1));
    pay_loyalty(&mut g);
    assert_eq!(g.counter_count(kiora, CounterKind::Loyalty), 1);
    g.move_object(kiora, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(draw).zone, Zone::Hand);
    play(&mut g, P, "Explore", None);
    for _ in 0..2 {
        let card = g.top_library_card(P).unwrap();
        branch(&mut g, Action::PlayLand { card });
        let next = g.top_library_card(P).unwrap();
        reject(&mut g, Action::PlayLand { card: next });
        settle(&mut g);
    }
    assert_eq!(g.state.players[0].life, 23);
    let fourth = g.top_library_card(P).unwrap();
    reject(&mut g, Action::PlayLand { card: fourth });
}

fn hit(g: &mut Game, source: CardId, target: Target, preventable: bool) {
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(source),
        target,
        amount: 1,
        combat: false,
        preventable,
    }]);
    g.advance_replacements(true);
}

#[test]
fn kiora_protects_both_directions_across_control_change_until_the_next_turn() {
    let mut g = scenario(P);
    let kiora = play(&mut g, P, KIORA, None);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    let ours = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    branch(&mut g, activate(kiora, 0));
    reject(&mut g, target(ours));
    let mut any = g.clone();
    aim(&mut any, Target::Card(land));
    pay_loyalty(&mut any);
    settle(&mut any);
    hit(&mut any, land, Target::Player(P), true);
    assert_eq!(any.state.players[0].life, 20);

    aim(&mut g, Target::Card(enemy));
    pay_loyalty(&mut g);
    assert_eq!(g.counter_count(kiora, CounterKind::Loyalty), 3);
    let mut stale = g.clone();
    stale.change_controller(stale.object_ref(enemy), P);
    settle(&mut stale);
    hit(&mut stale, enemy, Target::Player(Q), true);
    assert_eq!(stale.state.players[1].life, 19);

    settle(&mut g);
    reject(&mut g, activate(kiora, 1));
    g.move_object(kiora, Zone::Exile);
    g.change_controller(g.object_ref(enemy), P);
    hit(&mut g, ours, Target::Card(enemy), true);
    hit(&mut g, enemy, Target::Card(ours), true);
    assert_eq!(g.object_view(enemy).damage, 0);
    assert_eq!(g.object_view(ours).damage, 0);
    hit(&mut g, enemy, Target::Player(Q), false);
    assert_eq!(g.state.players[1].life, 19);
    for (active, life) in [(Q, 19), (P, 18)] {
        g.state.step = Step::End;
        passes(&mut g);
        assert_eq!(g.state.active, active);
        hit(&mut g, enemy, Target::Player(Q), true);
        assert_eq!(g.state.players[1].life, life);
    }
}

#[test]
fn kioras_emblem_outlives_her_and_makes_a_kraken_each_friendly_end_step() {
    let mut g = scenario(P);
    let kiora = play(&mut g, P, KIORA, None);
    reject(&mut g, activate(kiora, 2));
    g.add_counter(kiora, CounterKind::Loyalty, 3);
    branch(&mut g, activate(kiora, 2));
    pay_loyalty(&mut g);
    assert_eq!(g.object_view(kiora).zone, Zone::Graveyard);
    settle(&mut g);
    assert!(
        g.state
            .objects
            .iter()
            .any(|o| o.card == Card::from_catalogue_id(19709)
                && o.controller == P
                && o.zone == Zone::Command)
    );
    for (active, n) in [(P, 1), (Q, 1), (P, 2)] {
        g.state.active = active;
        g.begin_step(Step::End);
        g.give_priority();
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(tokens(&g).len(), n);
        for id in tokens(&g) {
            let v = g.object_view(id);
            assert_eq!(stats(&g, id), (9, 9));
            assert!(v.has_subtype("Kraken"));
            assert_eq!(
                (v.controller, v.colors, v.kinds),
                (P, colors::BLUE, CREATURE_KIND)
            );
            assert!(!g.object_has_rules_abilities(id));
        }
    }
}

#[test]
fn peregrination_reveals_both_basics_and_scries_after_the_shuffle_at_every_count() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Island", Zone::Library);
    let other = put(&mut g, P, "Plains", Zone::Library);
    let wrong = put(&mut g, P, "Prairie Stream", Zone::Library);
    let spell = put(&mut g, P, "Peregrination", Zone::Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    assert!(g.observe(Q).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: wrong });
    for n in 0..=2 {
        let mut trial = g.clone();
        for card in [land, other].into_iter().take(n) {
            branch(&mut trial, Action::ChooseSearch { card });
        }
        branch(&mut trial, Action::FinishSearch);
        if n == 2 {
            branch(&mut trial, Action::ChooseSearchBattlefield { card: other });
            assert!(
                trial
                    .observe(Q)
                    .known_hand
                    .contains(&trial.object_ref(land))
            );
            assert_eq!(trial.object_view(land).zone, Zone::Hand);
        }
        if n > 0 {
            let id = if n == 2 { other } else { land };
            assert_eq!(trial.object_view(id).zone, Zone::Battlefield);
            assert!(trial.object_view(id).tapped);
        }
        assert_ne!(trial.state.rng.0, g.state.rng.0);
        let top = trial.top_library_card(P).unwrap();
        assert!(trial.observe(Q).library_choice.is_none());
        assert_eq!(trial.observe(P).library_choice.unwrap().remaining.len(), 1);
        branch(
            &mut trial,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Bottom,
            },
        );
        assert_eq!(trial.state.players[0].library.first(), Some(&top));
        assert_eq!(trial.object_view(spell).zone, Zone::Graveyard);
    }
}

#[test]
fn wayfinder_can_decline_a_land_from_a_short_public_reveal() {
    let mut g = scenario(P);
    while let Some(id) = g.top_library_card(P) {
        g.move_object(id, Zone::Exile);
    }
    let land = put(&mut g, P, "Mountain", Zone::Library);
    let miss = put(&mut g, P, "Bear Cub", Zone::Library);
    let satyr = put(&mut g, P, "Satyr Wayfinder", Zone::Hand);
    cast(&mut g, satyr, None);
    passes(&mut g);
    passes(&mut g);
    let seen = g.observe(P).library_selection.unwrap();
    assert!(seen.public);
    assert_eq!(seen.remaining.len(), 2);
    reject(&mut g, Action::SelectLibrary { card: miss });
    assert!(
        g.legal_actions()
            .contains(&Action::SelectLibrary { card: land })
    );
    branch(&mut g, Action::FinishLibrarySelection);
    settle(&mut g);
    for id in [land, miss] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert!(g.state.players[0].library.is_empty());
}

#[test]
fn courser_rewards_fetched_lands_without_consuming_the_land_play() {
    let mut g = scenario(P);
    put(&mut g, P, COURSER, Zone::Battlefield);
    let opposing = put(&mut g, Q, "Forest", Zone::Hand);
    g.move_object(opposing, Zone::Battlefield);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    let land = put(&mut g, P, "Island", Zone::Library);
    let spell = put(&mut g, P, "Cultivate", Zone::Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    act(&mut g, Action::ChooseSearch { card: land });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
    let card = g.top_library_card(P).unwrap();
    act(&mut g, Action::PlayLand { card });
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
}
