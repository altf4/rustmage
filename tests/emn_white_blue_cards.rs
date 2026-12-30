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

fn order_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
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
    let object = game.object_ref(shot);
    assert_eq!(offer.remaining, [object]);
    assert_eq!(game.object_view(queller).zone, Zone::Hand);

    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(shot).zone, Zone::Exile);

    let available = game.state.players[Q.index()].mana;
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    aim(&mut game, Target::Player(P));
    pay_if_requested(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(game.state.players[Q.index()].mana, available);
    settle(&mut game);
    assert_eq!(game.object_view(shot).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 18);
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

    game.finish_cleanup();
    assert_eq!(game.state.active, Q);
    assert!(game.object_view(targets[1]).tapped);
    game.finish_cleanup();
    assert_eq!(game.state.active, P);
    assert!(game.object_view(targets[0]).tapped);
    game.finish_cleanup();
    assert!(!game.object_view(targets[1]).tapped);
    game.finish_cleanup();
    assert!(!game.object_view(targets[0]).tapped);

    let mut game = scenario(P);
    let outlet = put(&mut game, P, "Olivia's Dragoon", Zone::Battlefield);
    let spell = put(&mut game, P, "Chilling Grasp", Zone::Hand);
    let target = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    start(&mut game, outlet, 0);
    let in_hand = game.object_ref(spell);
    act(&mut game, Action::ChooseAdditionalCost { object: in_hand });
    pay_if_requested(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    let payment = [0, 1, 0, 0, 0, 3];
    game.state.players[P.index()].mana = payment;
    passes(&mut game);
    let object = game.object_ref(spell);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    aim(&mut game, Target::Card(target));
    act(&mut game, Action::PayCosts { payment });
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Madness
    );
    settle(&mut game);
    assert!(game.object_view(target).tapped);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn outrider_selects_one_human_privately_and_deploy_puts_two_walkers_in_play() {
    let mut game = scenario(P);
    let outrider = put(&mut game, P, "Courageous Outrider", Zone::Hand);
    let [land, human, bear, hidden] = ["Island", "Fencing Ace", "Grizzly Bears", "Shock"]
        .map(|name| put(&mut game, P, name, Zone::Library));
    cast(&mut game, outrider, None);
    passes(&mut game);
    passes(&mut game);
    assert!(game.observe(Q).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: bear });
    act(&mut game, Action::SelectLibrary { card: human });
    act(&mut game, Action::FinishLibrarySelection);
    for card in [bear, land, hidden] {
        if game
            .legal_actions()
            .contains(&Action::OrderLibraryBottom { card })
        {
            act(&mut game, Action::OrderLibraryBottom { card });
        }
    }
    assert_eq!(game.object_view(human).zone, Zone::Hand);
    assert!(game.observe(Q).known_hand.contains(&game.object_ref(human)));
    for card in [bear, land, hidden] {
        assert_eq!(game.object_view(card).zone, Zone::Library);
        assert!(!game.observe(Q).known_hand.contains(&game.object_ref(card)));
    }

    let mut game = scenario(P);
    let spell = put(&mut game, P, "Deploy the Gatewatch", Zone::Hand);
    let [first, miss, second] = ["Dovin Baan", "Serra Angel", "Jace, Arcane Strategist"]
        .map(|name| put(&mut game, P, name, Zone::Library));
    cast(&mut game, spell, None);
    passes(&mut game);
    assert!(game.observe(Q).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: miss });
    for card in [first, second] {
        act(&mut game, Action::SelectLibrary { card });
    }
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(miss).zone, Zone::Library);
    assert_eq!(game.counter_count(first, CounterKind::Loyalty), 3);
    assert_eq!(game.counter_count(second, CounterKind::Loyalty), 4);
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn coax_can_recover_own_face_up_eldrazi_from_exile() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Distended Mindbender", Zone::Exile);
    let foreign = put(&mut game, Q, "Distended Mindbender", Zone::Exile);
    let hidden = put(&mut game, P, "Distended Mindbender", Zone::Exile);
    let noneldrazi = put(&mut game, P, "Ornithopter", Zone::Exile);
    let reference = game.object_ref(hidden);
    game.remember_face_down_exile(reference, 1 << P.index(), None);
    let spell = put(&mut game, P, "Coax from the Blind Eternities", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    for card in [foreign, hidden, noneldrazi] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::ChooseSearch { card: own });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(hidden).zone, Zone::Exile);
}

#[test]
fn fortune_s_favor_has_exact_opposing_partition_and_hidden_choice() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Fortune's Favor", Zone::Hand);
    let [unchosen, a, b, c, d] = ["Plains", "Opt", "Shock", "Divination", "Grizzly Bears"]
        .map(|name| put(&mut game, P, name, Zone::Library))
        .map(|id| game.object_ref(id));
    cast(&mut game, spell, Some(Target::Player(Q)));
    passes(&mut game);
    assert_eq!(game.actor(), Some(Q));
    assert!(game.observe(P).library_piles.is_none());
    reject(
        &mut game,
        Action::AssignLibraryPile {
            object: unchosen,
            pile: LibraryPile::FaceDown,
        },
    );
    for (object, pile) in [
        (a, LibraryPile::FaceUp),
        (b, LibraryPile::FaceDown),
        (c, LibraryPile::FaceDown),
        (d, LibraryPile::FaceDown),
    ] {
        act(&mut game, Action::AssignLibraryPile { object, pile });
    }
    assert_eq!(game.actor(), Some(P));
    let view = game.observe(P).library_piles.unwrap();
    assert_eq!(view.face_down_count, 3);
    assert!(view.face_down.is_none());
    assert_eq!(view.face_up[0].reference, a);
    act(
        &mut game,
        Action::ChooseLibraryPile {
            pile: LibraryPile::FaceDown,
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(a.card).zone, Zone::Graveyard);
    for card in [b, c, d] {
        assert_eq!(game.object_view(card.card).zone, Zone::Hand);
    }
    assert_eq!(game.top_library_card(P), Some(unchosen.card));
}

#[test]
fn homunculus_restricts_its_mana_and_reader_reduces_only_instant_sorcery() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Curious Homunculus", Zone::Battlefield);
    let creature = put(&mut game, P, "Ornithopter", Zone::Hand);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let draw = put(&mut game, P, "Divination", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 1, 0];
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana {card, ..} if *card == source),
    );
    assert!(game.object_view(source).tapped);
    reject(&mut game, Action::AnnounceCast { card: bear });
    game.state.players[P.index()].mana[1] = 1;
    game.state.players[P.index()].mana[5] += 1;
    act(&mut game, Action::AnnounceCast { card: draw });
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 2],
        },
    );
    settle(&mut game);
    for name in ["Opt", "Shock"] {
        put(&mut game, P, name, Zone::Graveyard);
    }
    step(&mut game, Step::Upkeep);
    settle(&mut game);
    assert_eq!(game.object_view(source).name, "Voracious Reader");
    assert_eq!(stats(&game, source), (3, 4));

    step(&mut game, Step::Main1);
    let draw = put(&mut game, P, "Divination", Zone::Hand);
    game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut game, draw, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (4, 5));
    game.state.players[P.index()].mana[4] = 1;
    reject(&mut game, Action::AnnounceCast { card: bear });
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (4, 5));
}

#[test]
fn docent_builds_a_wizard_cohort_then_its_back_boosts_the_exact_factory() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Docent of Perfection", Zone::Battlefield);
    let own = [(); 2].map(|()| put(&mut game, P, "Vodalian Arcanist", Zone::Battlefield));
    let enemy = put(&mut game, Q, "Vodalian Arcanist", Zone::Battlefield);
    let first = put(&mut game, P, "Shock", Zone::Hand);
    let second = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, first, Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.object_view(source).name, "Final Iteration");
    assert_eq!(stats(&game, source), (6, 5));
    for wizard in own {
        assert_eq!(stats(&game, wizard), (3, 4));
        assert!(game.keywords(wizard).contains(Keywords::FLYING));
    }
    assert_eq!(stats(&game, enemy), (1, 3));
    cast(&mut game, second, Some(Target::Player(Q)));
    settle(&mut game);
    let tokens = game.controlled_token_ids(P).collect::<Vec<_>>();
    assert_eq!(tokens.len(), 2);
    for id in tokens {
        let token = game.object_view(id);
        assert_eq!(token.card, Card::from_catalogue_id(18019));
        assert!(!token.card.has_rules_abilities());
        assert_eq!(token.colors, 2);
        assert!(game.has_subtype(id, "Human") && game.has_subtype(id, "Wizard"));
        assert!(game.keywords(id).contains(Keywords::FLYING));
        assert_eq!(stats(&game, id), (3, 2));
    }
}

#[test]
fn extricator_sacrifices_other_permanents_then_its_back_uses_non_eldrazi() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Extricator of Sin", Zone::Hand);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let mana = [(); 2].map(|()| put(&mut game, P, "Forest", Zone::Battlefield));
    let donor = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, source, None);
    passes(&mut game);
    passes(&mut game);
    let own = game.object_ref(source);
    reject(&mut game, Action::Sacrifice { object: own });
    let object = game.object_ref(land);
    act(&mut game, Action::Sacrifice { object });
    settle(&mut game);
    let first = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).card, Card::from_catalogue_id(15992));
    delirium(&mut game, P);
    game.finish_cleanup();
    assert_eq!(game.state.active, Q);
    assert_eq!(game.object_view(source).name, "Extricator of Sin");
    game.finish_cleanup();
    assert_eq!((game.state.active, game.state.step), (P, Step::Upkeep));
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.object_view(source).name, "Extricator of Flesh");
    assert!(game.keywords(first).contains(Keywords::VIGILANCE));
    assert!(!game.keywords(donor).contains(Keywords::VIGILANCE));
    for card in mana {
        act(&mut game, Action::TapMana { card });
    }
    start(&mut game, source, 0);
    let invalid = game.object_ref(first);
    reject(&mut game, Action::ChooseAdditionalCost { object: invalid });
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_if_requested(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    assert!(game.object_view(source).tapped);
    assert_eq!(game.controlled_token_ids(P).count(), 2);
}

#[test]
fn faith_unbroken_exiles_while_the_exact_aura_holds_its_own_creature() {
    let mut game = scenario(P);
    let aura = put(&mut game, P, "Faith Unbroken", Zone::Hand);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Wind Drake", Zone::Battlefield);
    cast(&mut game, aura, Some(Target::Card(own)));
    passes(&mut game);
    aim(&mut game, Target::Card(enemy));
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Exile);
    assert_eq!(stats(&game, own), (4, 4));
    let removal = put(&mut game, P, "Disenchant", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(aura)));
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Battlefield);
    assert_eq!(game.object_view(enemy).controller, Q);
    assert_eq!(stats(&game, own), (2, 2));
}

#[test]
fn wanderer_uses_last_power_and_sanctifier_pays_an_exact_exile() {
    let mut game = scenario(P);
    let spirit = put(&mut game, P, "Mausoleum Wanderer", Zone::Battlefield);
    let sanctifier = put(&mut game, P, "Sanctifier of Souls", Zone::Battlefield);
    let donor = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let another = put(&mut game, P, "Selfless Spirit", Zone::Hand);
    cast(&mut game, another, None);
    passes(&mut game);
    order_triggers(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, spirit), (2, 2));
    assert_eq!(stats(&game, sanctifier), (3, 4));

    start(&mut game, sanctifier, 0);
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_if_requested(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Exile);
    passes(&mut game);
    order_triggers(&mut game);
    settle(&mut game);
    let token = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(game.object_view(token).card, Card::from_catalogue_id(5342));
    assert_eq!(stats(&game, spirit), (3, 3));
    assert_eq!(stats(&game, sanctifier), (4, 5));

    priority(&mut game, Q);
    let shot = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, shot, Some(Target::Player(P)));
    priority(&mut game, P);
    start(&mut game, spirit, 0);
    aim(&mut game, Target::Spell(shot));
    pay_if_requested(&mut game);
    assert_eq!(game.object_view(spirit).zone, Zone::Graveyard);
    passes(&mut game);
    assert_eq!(game.actor(), Some(Q));
    assert_eq!(game.observe(Q).resolution_payment.unwrap().cost.generic, 3);

    let mut paid = game.clone();
    act(
        &mut paid,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 3, 0],
        },
    );
    settle(&mut paid);
    assert_eq!(paid.state.players[P.index()].life, 18);

    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.object_view(shot).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn minds_dilation_exiles_only_for_the_opponents_first_spell_each_turn() {
    let mut game = scenario(P);
    permanent(&mut game, P, "Mind's Dilation");
    let second_top = put(&mut game, Q, "Mountain", Zone::Library);
    let first_top = put(&mut game, Q, "Opt", Zone::Library);
    let shots = [(); 2].map(|()| put(&mut game, Q, "Shock", Zone::Hand));
    priority(&mut game, Q);
    cast(&mut game, shots[0], Some(Target::Player(P)));
    passes(&mut game);
    assert_eq!(game.actor(), Some(P));
    assert_eq!(
        game.observe(P).resolution_free_casts.unwrap().remaining,
        [game.object_ref(first_top)]
    );
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    priority(&mut game, Q);
    cast(&mut game, shots[1], Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.object_view(first_top).zone, Zone::Exile);
    assert_eq!(game.top_library_card(Q), Some(second_top));
    assert_eq!(game.state.players[P.index()].life, 16);
}

#[test]
fn herald_taps_on_own_spirit_entry_and_niblis_on_instant_or_sorcery_cast() {
    let mut game = scenario(Q);
    let herald = put(&mut game, P, "Nebelgast Herald", Zone::Hand);
    let first = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    priority(&mut game, P);
    cast(&mut game, herald, None);
    passes(&mut game);
    aim(&mut game, Target::Card(first));
    settle(&mut game);
    assert!(game.object_view(first).tapped);
    assert!(game.keywords(herald).contains(Keywords::FLYING));

    let mut game = scenario(P);
    let niblis = put(&mut game, P, "Niblis of Frost", Zone::Battlefield);
    let foe = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let instant = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, instant, Some(Target::Player(Q)));
    while let Some(action) = game.legal_actions().into_iter().find(|action| {
        matches!(action, Action::PutTrigger { .. } | Action::FinishTargets)
            || *action
                == Action::ChooseTarget {
                    target: Target::Card(foe),
                }
    }) {
        act(&mut game, action);
    }
    settle(&mut game);
    assert_eq!(stats(&game, niblis), (4, 4));
    assert!(game.object_view(foe).tapped);
    assert!(
        game.observe(P)
            .next_controller_untap_locks
            .contains(&game.object_ref(foe))
    );
}

#[test]
fn selfless_spirit_sacrifices_as_a_cost_and_protects_its_resolving_cohort() {
    let mut game = scenario(P);
    let selfless = put(&mut game, P, "Selfless Spirit", Zone::Battlefield);
    let protected = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let unprotected = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    start(&mut game, selfless, 0);
    pay_if_requested(&mut game);
    assert_eq!(game.object_view(selfless).zone, Zone::Graveyard);
    assert!(!game.keywords(protected).contains(Keywords::INDESTRUCTIBLE));
    settle(&mut game);
    assert!(game.keywords(protected).contains(Keywords::INDESTRUCTIBLE));
    assert!(
        !game
            .keywords(unprotected)
            .contains(Keywords::INDESTRUCTIBLE)
    );
    let later = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    game.move_object(later, Zone::Battlefield);
    assert!(!game.keywords(later).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn wharf_infiltrator_loots_after_combat_and_turns_discarded_creatures_into_horrors() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Wharf Infiltrator", Zone::Battlefield);
    let discarded = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let kept = put(&mut game, P, "Divination", Zone::Library);
    let lands = [(); 2].map(|()| put(&mut game, P, "Forest", Zone::Battlefield));
    step(&mut game, Step::BeginCombat);
    passes(&mut game);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    for _ in 0..8 {
        if game
            .legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
        {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert!(game.keywords(source).contains(Keywords::SKULK));
    assert_eq!(game.state.players[Q.index()].life, 19);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::Discard { card: discarded });
    assert_eq!(game.object_view(kept).zone, Zone::Hand);
    for card in lands {
        act(&mut game, Action::TapMana { card });
    }
    passes(&mut game);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 2, 0],
        },
    );
    settle(&mut game);
    let token = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(game.object_view(token).card, Card::from_catalogue_id(15992));
    assert_eq!(stats(&game, token), (3, 2));
}

#[test]
fn tamiyo_emblem_casts_from_its_controllers_hand_for_free() {
    let mut game = scenario(P);
    let walker = permanent(&mut game, P, "Tamiyo, Field Researcher");
    let loyalty = game.counter_count(walker, CounterKind::Loyalty);
    game.add_counter(walker, CounterKind::Loyalty, 7 - loyalty);
    start(&mut game, walker, 2);
    pay_if_requested(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);
    assert!(game.observe(P).objects.iter().any(|object| {
        object.card == Card::from_catalogue_id(18022)
            && object.zone == Zone::Command
            && object.controller == P
    }));
    let spell = put(&mut game, P, "Divination", Zone::Hand);
    let in_graveyard = put(&mut game, P, "Divination", Zone::Graveyard);
    game.state.players[P.index()].mana = [0; 6];
    let free = |card| Action::AnnounceFree {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut game, free(in_graveyard));
    act(&mut game, free(spell));
    pay_if_requested(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 5);
}

#[test]
fn bruna_reanimates_on_cast_and_gisela_melds_both_owned_fronts() {
    let mut game = scenario(P);
    let gisela = put(&mut game, P, "Gisela, the Broken Blade", Zone::Battlefield);
    assert!(
        game.keywords(gisela)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK))
    );
    let bruna = put(&mut game, P, "Bruna, the Fading Light", Zone::Hand);
    let target = put(&mut game, P, "Fencing Ace", Zone::Graveyard);
    cast(&mut game, bruna, None);
    aim(&mut game, Target::Card(target));
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert!(
        game.keywords(bruna)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    step(&mut game, Step::End);
    passes(&mut game);
    let partner = game.object_ref(bruna);
    act(&mut game, Action::ChooseEffectObject { object: partner });
    settle(&mut game);
    let combined = game.observe(P).melded_permanents[0].object.card;
    assert_eq!(
        game.object_view(combined).name,
        "Brisela, Voice of Nightmares"
    );
    assert_eq!(stats(&game, combined), (9, 10));
    assert!(
        game.keywords(combined).contains(
            Keywords::FLYING
                .union(Keywords::FIRST_STRIKE)
                .union(Keywords::VIGILANCE)
                .union(Keywords::LIFELINK),
        )
    );
    step(&mut game, Step::Main1);
    game.state.active = Q;
    game.state.priority = Q;
    let cheap = put(&mut game, Q, "Grizzly Bears", Zone::Hand);
    let admissible = put(&mut game, Q, "Hill Giant", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: cheap });
    cast(&mut game, admissible, None);
    settle(&mut game);
    assert_eq!(game.object_view(admissible).zone, Zone::Battlefield);

    priority(&mut game, P);
    let destroy = put(&mut game, P, "Murder", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(combined)));
    passes(&mut game);
    let order = game.observe(P).meld_ordering_choice.unwrap();
    assert_eq!(order.destination, Zone::Graveyard);
    assert!(game.observe(Q).meld_ordering_choice.is_none());
    act(
        &mut game,
        Action::ChooseMeldOrder {
            first: order.components[1],
        },
    );
    for card in [gisela, bruna] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

fn mode(game: &mut Game, card: CardId, mode: u16) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseMode { mode });
}

#[test]
fn borrowed_grace_needs_two_white_for_both_mode_effects() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let card = put(&mut game, P, "Borrowed Grace", Zone::Hand);
    game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 8];
    let mut short = game.clone();
    act(&mut short, Action::AnnounceCast { card });
    reject(&mut short, Action::ChooseMode { mode: 2 });
    game.state.players[P.index()].mana[0] = 2;
    mode(&mut game, card, 2);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, own), (4, 4));
    assert_eq!(stats(&game, other), (2, 2));
}

#[test]
fn blessed_alliance_combines_life_untap_and_exact_attacker_sacrifice() {
    let mut game = scenario(Q);
    let card = put(&mut game, P, "Blessed Alliance", Zone::Hand);
    let friendly = [(); 2].map(|()| put(&mut game, P, "Grizzly Bears", Zone::Battlefield));
    let foe = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let plains = put(&mut game, P, "Plains", Zone::Battlefield);
    let forests = [(); 5].map(|()| put(&mut game, P, "Forest", Zone::Battlefield));
    for id in friendly {
        game.state.objects[id as usize].tapped = true;
    }
    step(&mut game, Step::BeginCombat);
    passes(&mut game);
    act(&mut game, Action::Attack { card: foe });
    act(&mut game, Action::FinishAttackers);
    priority(&mut game, P);
    for card in [plains].into_iter().chain(forests) {
        act(&mut game, Action::TapMana { card });
    }
    mode(&mut game, card, 6);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    for card in friendly {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    aim(&mut game, Target::Player(Q));
    pay(&mut game);
    passes(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let invalid = game.object_ref(idle);
    let actual = game.object_ref(foe);
    reject(&mut game, Action::Sacrifice { object: invalid });
    act(&mut game, Action::Sacrifice { object: actual });
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 24);
    for card in friendly {
        assert!(!game.object_view(card).tapped);
    }
    assert_eq!(game.object_view(idle).zone, Zone::Battlefield);
    assert_eq!(game.object_view(foe).zone, Zone::Graveyard);
}

#[test]
fn collective_effort_taps_two_donors_then_resolves_three_modes() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Collective Effort", Zone::Hand);
    let donors = [(); 2].map(|()| put(&mut game, P, "Grizzly Bears", Zone::Battlefield));
    let large = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    let small = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let enchantment = put(&mut game, Q, "Glorious Anthem", Zone::Battlefield);
    for donor in donors {
        game.state.objects[donor as usize].summoning_sick = true;
    }
    mode(&mut game, spell, 6);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    aim(&mut game, Target::Card(large));
    aim(&mut game, Target::Card(enchantment));
    aim(&mut game, Target::Player(P));
    pay_if_requested(&mut game);
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseCastCost { .. }))
    {
        act(&mut game, action);
    }
    for card in donors {
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    pay_if_requested(&mut game);
    for card in donors {
        assert!(game.object_view(card).tapped);
    }
    settle(&mut game);
    for card in [large, enchantment] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(game.object_view(small).zone, Zone::Battlefield);
    for card in donors {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
    }
}

#[test]
fn providence_sets_life_on_the_first_upkeep_even_when_its_owner_goes_second() {
    let card = Card::from_name("Providence").unwrap();
    let mut game = Game::new(Config {
        decks: [vec![Card::Forest; 12], vec![card; 12]],
        seed: 20261229,
        starting_player: P,
        deck_rules: DeckRules::Freeform,
    })
    .unwrap();
    act(&mut game, Action::Keep);
    act(&mut game, Action::Keep);
    if game.actor() == Some(P) {
        act(&mut game, Action::FinishOpeningHand);
    }
    assert_eq!(game.actor(), Some(Q));
    let choice = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::RevealOpeningHand { .. }))
        .unwrap();
    let Action::RevealOpeningHand { object } = choice else {
        unreachable!()
    };
    act(&mut game, choice);
    assert!(game.observe(P).known_hand.contains(&object));
    act(&mut game, Action::FinishOpeningHand);
    assert_eq!((game.state.active, game.state.step), (P, Step::Upkeep));
    assert_eq!(game.state.players[Q.index()].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 26);
    assert_eq!(game.object_view(object.card).zone, Zone::Hand);

    let mut game = scenario(P);
    game.gain_life(P, 12);
    let spell = put(&mut game, P, "Providence", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 26);
}
