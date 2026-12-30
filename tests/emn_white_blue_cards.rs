//! Played Eldritch Moon white and blue card scenarios.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn priority(game: &mut Game, player: Player) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(player));
}

fn aim(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn start(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn pay_if_requested(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn permanent(game: &mut Game, player: Player, name: &str) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield, "{name}");
    card
}

fn step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.prepare_triggers();
}

fn delirium(game: &mut Game, player: Player) {
    for name in ["Forest", "Wind Drake", "Shock", "Divination"] {
        put(game, player, name, Zone::Graveyard);
    }
}

#[test]
fn repel_and_summary_distinguish_source_and_stack_kinds() {
    let mut game = scenario(P);
    let repel = put(&mut game, P, "Repel the Abominable", Zone::Hand);
    cast(&mut game, repel, None);
    settle(&mut game);
    priority(&mut game, Q);
    let shot = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, shot, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);

    let mut game = scenario(P);
    let pegasus = put(&mut game, P, "Sunmane Pegasus", Zone::Battlefield);
    start(&mut game, pegasus, 0);
    pay_if_requested(&mut game);
    let threat = put(&mut game, P, "Hullbreaker Horror", Zone::Hand);
    let answer = put(&mut game, P, "Summary Dismissal", Zone::Hand);
    cast(&mut game, threat, None);
    cast(&mut game, answer, None);
    passes(&mut game);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(threat).zone, Zone::Exile);
    assert_eq!(game.object_view(answer).zone, Zone::Graveyard);
    assert!(!game.keywords(pegasus).contains(Keywords::VIGILANCE));
}

#[test]
fn lunar_force_sacrifices_itself_against_an_uncounterable_spell() {
    let mut game = scenario(P);
    let force = permanent(&mut game, P, "Lunar Force");
    priority(&mut game, Q);
    let uncounterable = put(&mut game, Q, "Hullbreaker Horror", Zone::Hand);
    cast(&mut game, uncounterable, None);
    settle(&mut game);
    assert_eq!(game.object_view(force).zone, Zone::Graveyard);
    assert_eq!(game.object_view(uncounterable).zone, Zone::Battlefield);

    let mut game = scenario(P);
    let force = permanent(&mut game, P, "Lunar Force");
    priority(&mut game, Q);
    let shot = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, shot, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.object_view(force).zone, Zone::Graveyard);
    assert_eq!(game.object_view(shot).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn spell_queller_links_the_exact_spell_and_lets_its_owner_cast_it() {
    let mut game = scenario(Q);
    let shot = put(&mut game, Q, "Shock", Zone::Hand);
    let queller = put(&mut game, P, "Spell Queller", Zone::Hand);
    let removal = put(&mut game, Q, "Unsummon", Zone::Hand);
    cast(&mut game, shot, Some(Target::Player(P)));
    priority(&mut game, P);
    cast(&mut game, queller, None);
    passes(&mut game);
    aim(&mut game, Target::Spell(shot));
    settle(&mut game);
    assert_eq!(game.object_view(shot).zone, Zone::Exile);
    assert!(game.keywords(queller).contains(Keywords::FLYING));
    priority(&mut game, Q);
    cast(&mut game, removal, Some(Target::Card(queller)));
    passes(&mut game);
    passes(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let offer = game.observe(Q).resolution_free_casts.unwrap();
    assert_eq!(offer.remaining, [game.object_ref(shot)]);
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.object_view(shot).zone, Zone::Exile);
    assert_eq!(game.object_view(queller).zone, Zone::Hand);
}

#[test]
fn aid_offers_off_turn_aura_and_attaches_exact_equipment() {
    let mut game = scenario(Q);
    let aid = put(&mut game, P, "Sigarda's Aid", Zone::Battlefield);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut game, P, "Pacifism", Zone::Hand);
    let artifact = put(&mut game, P, "Mind Stone", Zone::Hand);
    let sword = put(&mut game, P, "Short Sword", Zone::Hand);
    priority(&mut game, P);
    reject(&mut game, Action::AnnounceCast { card: artifact });
    cast(&mut game, aura, Some(Target::Card(other)));
    settle(&mut game);
    assert_eq!(
        game.state.objects[aura as usize].attached_to,
        Some(game.object_ref(other))
    );
    priority(&mut game, P);
    cast(&mut game, sword, None);
    passes(&mut game);
    aim(&mut game, Target::Card(own));
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(
        game.state.objects[sword as usize].attached_to,
        Some(game.object_ref(own))
    );
    assert_eq!(game.object_view(aid).zone, Zone::Battlefield);
}

#[test]
fn identity_thief_keeps_the_exact_target_out_until_the_end_step() {
    let mut game = scenario(P);
    let thief = put(&mut game, P, "Identity Thief", Zone::Battlefield);
    let target = put(&mut game, Q, "Wind Drake", Zone::Battlefield);
    let old = game.object_ref(target);
    game.add_counter(target, CounterKind::PlusOne, 1);
    step(&mut game, Step::BeginCombat);
    passes(&mut game);
    act(&mut game, Action::Attack { card: thief });
    act(&mut game, Action::FinishAttackers);
    aim(&mut game, Target::Card(target));
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    assert_eq!(game.object_view(thief).name, "Wind Drake");
    assert_eq!(stats(&game, thief), (2, 2));
    assert!(game.object_view(thief).attacking);
    step(&mut game, Step::End);
    settle(&mut game);
    assert_eq!(game.object_view(target).controller, Q);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    assert_ne!(game.object_ref(target), old);
    assert_eq!(game.object_view(thief).name, "Wind Drake");
    game.finish_cleanup();
    assert_eq!(game.object_view(thief).name, "Identity Thief");
}

#[test]
fn archive_scry_is_private_and_lonely_vigil_keeps_defender_at_delirium() {
    let mut game = scenario(P);
    let archive = put(&mut game, P, "Geist of the Archives", Zone::Battlefield);
    let vigil = put(&mut game, P, "Geist of the Lonely Vigil", Zone::Battlefield);
    let top = put(&mut game, P, "Opt", Zone::Library);
    step(&mut game, Step::Upkeep);
    passes(&mut game);
    assert_eq!(game.observe(P).library_choice.unwrap().remaining[0].id, top);
    assert!(game.observe(Q).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    step(&mut game, Step::BeginCombat);
    passes(&mut game);
    reject(&mut game, Action::Attack { card: archive });
    reject(&mut game, Action::Attack { card: vigil });
    delirium(&mut game, P);
    assert!(
        game.keywords(vigil)
            .contains(Keywords::DEFENDER.union(Keywords::FLYING))
    );
    act(&mut game, Action::Attack { card: vigil });
}

#[test]
fn give_no_ground_enables_three_blocks_with_one_creature() {
    let mut game = scenario(P);
    let attackers = [(); 3].map(|()| put(&mut game, P, "Grizzly Bears", Zone::Battlefield));
    let blocker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, Q, "Give No Ground", Zone::Hand);
    let plains = put(&mut game, Q, "Plains", Zone::Battlefield);
    let forests = [(); 3].map(|()| put(&mut game, Q, "Forest", Zone::Battlefield));
    step(&mut game, Step::BeginCombat);
    passes(&mut game);
    for card in attackers {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    priority(&mut game, Q);
    for card in [plains].into_iter().chain(forests) {
        act(&mut game, Action::TapMana { card });
    }
    cast(&mut game, spell, Some(Target::Card(blocker)));
    settle(&mut game);
    assert_eq!(stats(&game, blocker), (4, 8));
    priority(&mut game, P);
    passes(&mut game);
    for attacker in attackers {
        act(&mut game, Action::Block { blocker, attacker });
    }
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn angler_mills_to_transform_then_requires_opponents_to_attack() {
    let mut game = scenario(Q);
    let source = put(&mut game, P, "Grizzled Angler", Zone::Battlefield);
    let foe = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Library);
    let colorless = put(&mut game, P, "Ornithopter", Zone::Library);
    priority(&mut game, P);
    start(&mut game, source, 0);
    pay_if_requested(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.object_view(colorless).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).name, "Grisly Anglerfish");
    assert_eq!(stats(&game, source), (4, 5));
    priority(&mut game, P);
    start(&mut game, source, 0);
    pay_if_requested(&mut game);
    settle(&mut game);
    step(&mut game, Step::BeginCombat);
    priority(&mut game, Q);
    passes(&mut game);
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: foe });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn rider_counts_gross_turn_life_gain_in_either_end_step() {
    let mut game = scenario(Q);
    let source = put(&mut game, P, "Lone Rider", Zone::Battlefield);
    assert!(
        game.keywords(source)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK))
    );
    game.gain_life(P, 3);
    let shot = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, shot, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
    step(&mut game, Step::End);
    settle(&mut game);
    assert_eq!(game.object_view(source).name, "It That Rides as One");
    assert_eq!(stats(&game, source), (4, 4));
    assert!(
        game.keywords(source).contains(
            Keywords::FIRST_STRIKE
                .union(Keywords::LIFELINK)
                .union(Keywords::TRAMPLE)
        )
    );
}

#[test]
fn long_road_home_returns_the_owner_s_exact_creature_with_a_counter() {
    let mut game = scenario(P);
    let source = put(&mut game, Q, "Wind Drake", Zone::Battlefield);
    let original = game.object_ref(source);
    game.change_controller(original, P);
    game.add_counter(source, CounterKind::PlusOne, 3);
    let spell = put(&mut game, P, "Long Road Home", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    step(&mut game, Step::End);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_eq!(game.object_view(source).controller, Q);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    assert_ne!(game.object_ref(source), original);
}

#[test]
fn peace_of_mind_discards_as_a_cost_before_gaining_life() {
    let mut game = scenario(P);
    let source = permanent(&mut game, P, "Peace of Mind");
    let chosen = put(&mut game, P, "Forest", Zone::Hand);
    let object = game.object_ref(chosen);
    start(&mut game, source, 0);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_if_requested(&mut game);
    assert_eq!(game.object_view(chosen).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 23);
}

#[test]
fn thalia_and_subjugator_tap_only_their_own_printed_cohorts() {
    let mut game = scenario(P);
    let thalia = permanent(&mut game, P, "Thalia, Heretic Cathar");
    assert!(game.keywords(thalia).contains(Keywords::FIRST_STRIKE));
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Hand);
    let nonbasic = put(&mut game, Q, "Labyrinth of Skophos", Zone::Hand);
    let basic = put(&mut game, Q, "Forest", Zone::Hand);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    for card in [creature, nonbasic, basic, own] {
        game.move_object(card, Zone::Battlefield);
    }
    for card in [creature, nonbasic] {
        assert!(game.object_view(card).tapped);
    }
    for card in [basic, own] {
        assert!(!game.object_view(card).tapped);
    }
    let untapped_foe = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let angel = permanent(&mut game, P, "Subjugator Angel");
    assert!(game.keywords(angel).contains(Keywords::FLYING));
    assert!(game.object_view(untapped_foe).tapped);
    for card in [basic, own, angel] {
        assert!(!game.object_view(card).tapped);
    }
}

#[test]
fn lancers_searches_for_a_legendary_noncreature() {
    let mut game = scenario(P);
    let legendary = put(&mut game, P, "Inventors' Fair", Zone::Library);
    let ordinary = put(&mut game, P, "Solemn Simulacrum", Zone::Library);
    let source = put(&mut game, P, "Thalia's Lancers", Zone::Hand);
    cast(&mut game, source, None);
    passes(&mut game);
    passes(&mut game);
    assert!(game.keywords(source).contains(Keywords::FIRST_STRIKE));
    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: ordinary });
    act(&mut game, Action::ChooseSearch { card: legendary });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(legendary).zone, Zone::Hand);
    assert!(
        game.observe(Q)
            .known_hand
            .contains(&game.object_ref(legendary))
    );
}

#[test]
fn scour_needs_four_own_card_types_and_draws_three() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Scour the Laboratory", Zone::Hand);
    delirium(&mut game, Q);
    game.state.players[P.index()].mana = [0, 2, 0, 0, 0, 2];
    reject(&mut game, Action::AnnounceCast { card: spell });
    delirium(&mut game, P);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);
}

#[test]
fn chilling_grasp_taps_two_then_locks_each_next_untap() {
    let mut game = scenario(P);
    let targets = [P, Q].map(|player| put(&mut game, player, "Grizzly Bears", Zone::Battlefield));
    let spell = put(&mut game, P, "Chilling Grasp", Zone::Hand);
    announce(&mut game, spell, &targets.map(Target::Card));
    settle(&mut game);
    for card in targets {
        assert!(game.object_view(card).tapped);
        assert!(
            game.observe(P)
                .next_controller_untap_locks
                .contains(&game.object_ref(card))
        );
    }
    assert_eq!(
        game.observe(P)
            .objects
            .iter()
            .filter(|view| targets.contains(&view.id) && view.tapped)
            .count(),
        2
    );
}
