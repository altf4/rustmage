//! Devotion and the five triggered or granted abilities on the Gods.
use crate::{bng_green_inspired_cards::*, forks::*, support::*};
use rustmage::PaidCastOrigin;
use rustmage_core::{cards::*, engine::*};

const EPHARA: &str = "Ephara, God of the Polis";
const KARAMETRA: &str = "Karametra, God of Harvests";
const MOGIS: &str = "Mogis, God of Slaughter";
const PHENAX: &str = "Phenax, God of Deception";
const XENAGOS: &str = "Xenagos, God of Revels";

#[test]
fn each_god_needs_seven_symbols_in_its_pair_and_keeps_indestructible() {
    for (name, first, second, size) in [
        (EPHARA, "Sea-Dasher Octopus", "Savannah Lions", (6, 5)),
        (KARAMETRA, "Colossal Dreadmaw", "Savannah Lions", (6, 7)),
        (MOGIS, "Walking Corpse", "Hill Giant", (7, 5)),
        (PHENAX, "Sea-Dasher Octopus", "Walking Corpse", (4, 7)),
        (XENAGOS, "Colossal Dreadmaw", "Hill Giant", (6, 5)),
    ] {
        let mut g = scenario(P);
        let god = put(&mut g, P, name, Zone::Hand);
        assert!(g.object_view(god).is_creature());
        cast(&mut g, god, None);
        assert!(g.object_view(god).is_creature());
        settle(&mut g);
        for _ in 0..if name == MOGIS { 4 } else { 2 } {
            put(&mut g, P, first, Zone::Battlefield);
        }
        for _ in 0..40 {
            put(&mut g, Q, second, Zone::Battlefield);
        }
        assert_eq!(g.object_view(god).kinds, ENCHANTMENT_KIND);
        assert!(!g.object_view(god).has_subtype("God"));
        assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
        let seventh = put(&mut g, P, second, Zone::Battlefield);
        assert_eq!(g.object_view(god).kinds, ENCHANTMENT_KIND | CREATURE_KIND);
        assert!(g.object_view(god).has_subtype("God"));
        assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
        assert_eq!(stats(&g, god), size);
        g.move_object(seventh, Zone::Exile);
        assert_eq!(g.object_view(god).kinds, ENCHANTMENT_KIND);
        assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
    }
}

fn upkeep(g: &mut Game) {
    g.state.step = Step::End;
    g.give_priority();
    act(g, Action::Pass);
    branch(g, Action::Pass);
    assert_eq!(g.state.step, Step::Upkeep);
}

fn bestow_wolf(g: &mut Game, host: CardId) {
    let wolf = put(g, P, "Nyxborn Wolf", Zone::Hand);
    let action = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(wolf),
        face: CastFace::Bestow,
        cost: ManaCost::with_symbols(4, &[ChoiceColor::Green]),
        origin: PaidCastOrigin::Ordinary,
        flash_surcharge: false,
    };
    act(g, action);
    aim(g, Target::Card(host));
    pay(g);
    assert_eq!(g.state.stack.len(), 1);
    settle(g);
    g.move_object(host, Zone::Exile);
    g.state_based_actions();
    assert!(g.is_creature(wolf));
}

#[test]
fn ephara_distinguishes_previous_incarnations_and_detachment_from_entry() {
    let mut g = scenario(P);
    for _ in 0..5 {
        put(&mut g, P, "Wind Drake", Zone::Battlefield);
    }
    let god = play(&mut g, P, EPHARA, None);
    assert!(g.is_creature(god));
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    bestow_wolf(&mut g, host);
    let mut alone = g.clone();
    upkeep(&mut alone);
    assert!(alone.state.stack.is_empty());
    assert_eq!(
        alone.observe(P).previous_creature_entries[0],
        PreviousCreatureEntries::Only(g.object_ref(god))
    );

    g.move_object(god, Zone::Exile);
    g.move_object(god, Zone::Battlefield);
    upkeep(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(god, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn ephara_draws_once_each_upkeep_for_departed_tokens_or_changed_controllers() {
    let mut g = scenario(P);
    let god = put(&mut g, P, EPHARA, Zone::Battlefield);
    let visitor = play(&mut g, P, "Bear Cub", None);
    g.change_controller(g.object_ref(visitor), Q);
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(god), Q);
    upkeep(&mut stolen);
    assert!(stolen.state.stack.is_empty());

    let mut visitor_only = g.clone();
    upkeep(&mut visitor_only);
    settle(&mut visitor_only);
    assert_eq!(visitor_only.state.players[0].cards_drawn_this_turn, 1);

    let token = Card::from_name("@token/bng-centaur").unwrap();
    g.create_tokens(P, token, 2, false);
    for id in tokens(&g) {
        g.move_object(id, Zone::Graveyard);
    }
    g.add_extra_turn(P, false);
    let draw = put(&mut g, P, "Shock", Zone::Library);
    upkeep(&mut g);
    assert_eq!(g.state.active, P);
    assert_eq!(
        g.observe(Q).previous_creature_entries[0],
        PreviousCreatureEntries::Multiple
    );
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(draw).zone, Zone::Hand);
    assert!(!g.observe(Q).known_hand.contains(&g.object_ref(draw)));
    g.begin_step(Step::Upkeep);
    g.give_priority();
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    upkeep(&mut g);
    assert!(g.state.stack.is_empty());
}

#[test]
fn karametra_ignores_bestow_but_searches_even_after_a_counterspell() {
    let mut g = scenario(P);
    put(&mut g, P, KARAMETRA, Zone::Battlefield);
    let host = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    bestow_wolf(&mut g, host);
    for _ in 0..2 {
        put(&mut g, P, "Island", Zone::Battlefield);
    }
    let forest = put(&mut g, P, "Cinder Glade", Zone::Library);
    let plains = put(&mut g, P, "Prairie Stream", Zone::Library);
    let wrong = put(&mut g, P, "Island", Zone::Library);
    let counter = put(&mut g, Q, "Counterspell", Zone::Hand);
    let cub = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, cub, None);
    assert_eq!(g.state.stack.len(), 2);
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Spell(cub)));
    passes(&mut g);
    assert_eq!(g.object_view(cub).zone, Zone::Graveyard);
    passes(&mut g);
    let seed = g.state.rng.0;
    let mut no = g.clone();
    branch(&mut no, Action::ChooseOptional { accept: false });
    assert_eq!(no.state.rng.0, seed);
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert!(g.observe(Q).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: wrong });
    for found in [Some(forest), Some(plains), None] {
        let mut search = g.clone();
        if let Some(card) = found {
            branch(&mut search, Action::ChooseSearch { card });
        }
        branch(&mut search, Action::FinishSearch);
        assert_ne!(search.state.rng.0, seed);
        for id in [forest, plains] {
            assert_eq!(
                search.object_view(id).zone,
                if found == Some(id) {
                    Zone::Battlefield
                } else {
                    Zone::Library
                }
            );
            assert_eq!(search.object_view(id).tapped, found == Some(id));
        }
    }
}

#[test]
fn mogis_demands_a_real_sacrifice_only_on_the_opponents_upkeep() {
    let mut g = scenario(Q);
    put(&mut g, P, MOGIS, Zone::Battlefield);
    put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
    upkeep(&mut g);
    assert!(g.state.stack.is_empty());
    for (present, protected) in [(true, false), (false, false), (true, true)] {
        let mut trial = g.clone();
        let victim = present.then(|| put(&mut trial, Q, "Bear Cub", Zone::Battlefield));
        if protected {
            let tamiyo = put(
                &mut trial,
                Q,
                "Tamiyo, Collector of Tales",
                Zone::Battlefield,
            );
            trial.set_counters(tamiyo, Counters::of(CounterKind::Loyalty, 5));
        }
        upkeep(&mut trial);
        passes(&mut trial);
        if let Some(id) = victim {
            let choice = Action::ChooseAdditionalCost {
                object: trial.object_ref(id),
            };
            if !protected {
                assert_eq!(trial.actor(), Some(Q));
                let mut paid = trial.clone();
                branch(&mut paid, choice);
                branch(&mut paid, Action::PayResolutionMana { payment: [0; 6] });
                assert_eq!(paid.state.players[1].life, 20);
                assert_eq!(paid.object_view(id).zone, Zone::Graveyard);
            } else {
                reject(&mut trial, choice);
            }
        }
        if trial
            .legal_actions()
            .contains(&Action::DeclineResolutionMana)
        {
            branch(&mut trial, Action::DeclineResolutionMana);
        }
        assert_eq!(trial.state.players[1].life, 18);
        if let Some(id) = victim {
            assert_eq!(trial.object_view(id).zone, Zone::Battlefield);
        }
    }
}

fn mill(g: &mut Game, grant: Action, player: Player) {
    branch(g, grant);
    aim(g, Target::Player(player));
    if g.state.announcing.is_some() {
        pay(g);
    }
}

#[test]
fn phenax_uses_the_tapping_creatures_current_or_last_toughness() {
    let mut g = scenario(P);
    let god = put(&mut g, P, PHENAX, Zone::Battlefield);
    let cub = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let grantor = g.object_ref(god);
    let grant = |source| Action::AnnounceCreatureGrant {
        source,
        grantor,
        ability: 0,
    };
    reject(&mut g, grant(grantor));
    let wrong = grant(g.object_ref(other));
    reject(&mut g, wrong);
    let tap = grant(g.object_ref(cub));
    g.state.objects[cub as usize].summoning_sick = true;
    reject(&mut g, tap.clone());
    g.state.objects[cub as usize].summoning_sick = false;
    for player in [P, Q] {
        let mut branch = g.clone();
        mill(&mut branch, tap.clone(), player);
        assert!(branch.object_view(cub).tapped);
        assert!(!branch.object_view(god).tapped);
        let growth = put(&mut branch, P, "Giant Growth", Zone::Hand);
        cast(&mut branch, growth, Some(Target::Card(cub)));
        passes(&mut branch);
        branch.move_object(god, Zone::Exile);
        if player == Q {
            branch.move_object(cub, Zone::Exile);
            branch.move_object(cub, Zone::Battlefield);
        }
        settle(&mut branch);
        assert_eq!(branch.state.players[player.index()].library.len(), 3);
        assert_eq!(
            branch.state.players[player.other().index()].library.len(),
            8
        );
    }
    for _ in 0..4 {
        put(&mut g, P, "Wind Drake", Zone::Battlefield);
    }
    let seventh = put(&mut g, P, "Walking Corpse", Zone::Battlefield);
    mill(&mut g, grant(grantor), Q);
    for (lose_type, leave) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut trial = g.clone();
        if lose_type {
            trial.move_object(seventh, Zone::Exile);
        }
        if leave {
            trial.move_object(god, Zone::Exile);
        }
        settle(&mut trial);
        assert_eq!(
            trial.state.players[1].library.len(),
            if lose_type { 8 } else { 1 }
        );
    }
}

#[test]
fn xenagos_checks_another_controlled_target_and_snapshots_signed_power_each_combat() {
    let mut g = scenario(P);
    let god = put(&mut g, P, XENAGOS, Zone::Battlefield);
    for _ in 0..5 {
        put(&mut g, P, "Hill Giant", Zone::Battlefield);
    }
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let cub = play(&mut g, P, "Bear Cub", None);
    let mut negative = g.clone();
    play(&mut negative, P, "Sensory Deprivation", Some(cub));
    passes(&mut negative);
    aim(&mut negative, Target::Card(cub));
    settle(&mut negative);
    assert_eq!(stats(&negative, cub), (-2, 1));

    passes(&mut g);
    reject(&mut g, target(god));
    reject(&mut g, target(other));
    aim(&mut g, Target::Card(cub));
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(cub), Q);
    settle(&mut stolen);
    assert_eq!(stats(&stolen, cub), (2, 2));
    assert!(!stolen.keywords(cub).contains(Keywords::HASTE));
    let forest = put(&mut g, P, "Forest", Zone::Battlefield);
    act(&mut g, Action::TapMana { card: forest });
    let pump = put(&mut g, P, "Giant Growth", Zone::Hand);
    cast(&mut g, pump, Some(Target::Card(cub)));
    settle(&mut g);
    assert_eq!(stats(&g, cub), (10, 10));
    assert!(g.keywords(cub).contains(Keywords::HASTE));
    g.begin_step(Step::BeginCombat);
    g.give_priority();
    g.prepare_triggers();
    aim(&mut g, Target::Card(cub));
    settle(&mut g);
    assert_eq!(stats(&g, cub), (20, 20));
    g.finish_cleanup();
    assert_eq!(stats(&g, cub), (2, 2));
    assert!(!g.keywords(cub).contains(Keywords::HASTE));
}
