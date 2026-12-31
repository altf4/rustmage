//! Paid Fate Reforged interactions for white and blue cards.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn step(game: &mut Game, active: Player, step: Step) {
    game.state.active = active;
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

fn play(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    settle(game);
    card
}

fn attack(game: &mut Game, card: CardId) {
    step(game, P, Step::BeginCombat);
    passes(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn connect(game: &mut Game) {
    passes(game);
    act(game, Action::FinishBlockers);
    passes(game);
}

fn select(target: Target) -> Action {
    Action::ChooseTarget { target }
}

fn turn_up(game: &mut Game, card: CardId) {
    choose(
        game,
        |a| matches!(a, Action::BeginFaceUp { object, .. } if object.card == card),
    );
    choose(game, |a| matches!(a, Action::PayFaceUp { .. }));
}

fn empty_library(game: &mut Game, player: Player) {
    for &id in &game.state.players[player.index()].library.clone() {
        game.move_object(id, Zone::Exile);
    }
}

#[test]
fn lightform_and_cloudform_follow_the_manifest_through_turn_up() {
    for (form, bonus) in [
        ("Lightform", Keywords::LIFELINK),
        ("Cloudform", Keywords::HEXPROOF),
    ] {
        let mut game = scenario(P);
        let top = put(&mut game, P, "Hill Giant", Zone::Library);
        let aura = play(&mut game, form, None);
        let bearer = game.object_ref(top);
        assert_eq!(stats(&game, top), (2, 2));
        assert_eq!(game.observe(Q).face_down_permanents[0].underlying, None);
        assert!(game.has_subtype(aura, "Aura"));
        assert_eq!(game.object_view(aura).attached_to, Some(bearer));
        assert_eq!(game.keywords(top), Keywords::FLYING.union(bonus));
        turn_up(&mut game, top);
        assert_eq!(stats(&game, top), (3, 3));
        assert_eq!(game.object_view(aura).attached_to, Some(bearer));
        assert_eq!(game.keywords(top), Keywords::FLYING.union(bonus));
        if form == "Cloudform" {
            let other = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
            let shock = put(&mut game, Q, "Shock", Zone::Hand);
            let mut enemy = game.clone();
            act(&mut enemy, Action::Pass);
            act(&mut enemy, Action::AnnounceCast { card: shock });
            reject(&mut enemy, select(Target::Card(top)));
            act(&mut enemy, select(Target::Card(other)));
            play(&mut game, "Refocus", Some(Target::Card(top)));
            assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
        } else {
            let mut combat = game.clone();
            combat.state.objects[top as usize].summoning_sick = false;
            attack(&mut combat, top);
            connect(&mut combat);
            assert_eq!(combat.state.players[0].life, 23);
            assert_eq!(combat.state.players[1].life, 17);
        }
        game.move_object(aura, Zone::Hand);
        assert_eq!(game.keywords(top), Keywords::NONE);
        let mut empty = scenario(P);
        empty_library(&mut empty, P);
        let unattached = play(&mut empty, form, None);
        assert_eq!(empty.object_view(unattached).zone, Zone::Graveyard);
    }
}

#[test]
fn mastery_counts_live_creatures_when_a_controlled_permanent_turns_up() {
    let mut game = scenario(P);
    let mastery = play(&mut game, "Mastery of the Unseen", None);
    let bear = put(&mut game, P, "Bear Cub", Zone::Library);
    game.state.players[0].mana = [1, 0, 0, 0, 0, 3];
    act(
        &mut game,
        Action::Activate {
            card: mastery,
            ability: 0,
            target: None,
            payment: [1, 0, 0, 0, 0, 3],
            counter_payment: Counters::default(),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[0].mana, [0; 6]);
    assert_eq!(
        game.observe(P).face_down_permanents[0].underlying,
        Card::from_name("Bear Cub")
    );
    let mut theirs = game.clone();
    theirs.change_controller(theirs.object_ref(bear), Q);
    act(&mut theirs, Action::Pass);
    turn_up(&mut theirs, bear);
    assert!(theirs.state.stack.is_empty());
    assert_eq!(theirs.state.players[0].life, 20);

    game.state.players[0].mana = [8; 6];
    turn_up(&mut game, bear);
    assert_eq!(game.state.stack.len(), 1);
    put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    put(&mut game, P, "Hill Giant", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 22);

    // A face-up land triggers Mastery without counting itself as a creature.
    let land = put(&mut game, P, "Branch of Vitu-Ghazi", Zone::Hand);
    let branch = announce_hand_disguise(&mut game, land).card;
    pay(&mut game);
    settle(&mut game);
    turn_up(&mut game, branch);
    for _ in 0..12 {
        if game.state.pending == Pending::Priority && game.state.stack.is_empty() {
            break;
        }
        choose(&mut game, |a| {
            matches!(
                a,
                Action::Pass | Action::PutTrigger { .. } | Action::ChooseMana { .. }
            )
        });
    }
    assert_eq!(game.object_view(branch).kinds, LAND_KIND);
    assert_eq!(game.state.players[0].life, 24);
}

#[test]
fn sages_reverie_draw_and_stats_count_controlled_creature_auras_including_lightform() {
    let mut game = scenario(P);
    let bearer = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    play(&mut game, "Wild Growth", Some(Target::Card(land)));
    let other = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let hostile = put(&mut game, Q, "Pacifism", Zone::Battlefield);
    game.state.objects[hostile as usize].attached_to = Some(game.object_ref(other));
    let light = play(&mut game, "Lightform", None);
    let spell = put(&mut game, P, "Sage's Reverie", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(bearer)));
    passes(&mut game);
    assert_eq!(stats(&game, bearer), (4, 4));
    let mut fewer = game.clone();
    fewer.move_object(light, Zone::Hand);
    settle(&mut fewer);
    assert_eq!(fewer.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(stats(&fewer, bearer), (3, 3));
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 2);
    game.move_object(spell, Zone::Hand);
    assert_eq!(stats(&game, bearer), (2, 2));
}

#[test]
fn reality_shift_manifests_for_the_exiled_creatures_last_controller() {
    let mut game = scenario(P);
    let target = put(&mut game, P, "Aven Skirmisher", Zone::Battlefield);
    game.change_controller(game.object_ref(target), Q);
    let top = put(&mut game, Q, "Mindscour Dragon", Zone::Library);
    let spell = put(&mut game, P, "Reality Shift", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let mut empty = game.clone();
    empty_library(&mut empty, Q);
    settle(&mut empty);
    assert_eq!(empty.object_view(target).zone, Zone::Exile);
    assert!(empty.observe(P).face_down_permanents.is_empty());
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    assert_eq!(game.object_view(top).controller, Q);
    assert_eq!(game.observe(P).face_down_permanents[0].underlying, None);
    assert_eq!(
        game.observe(Q).face_down_permanents[0].underlying,
        Card::from_name("Mindscour Dragon")
    );
    assert_eq!(game.state.players[0].library.len(), 8);
}

#[test]
fn write_into_being_conceals_both_the_choice_and_the_remaining_cards_destination() {
    let mut game = scenario(P);
    let second = put(&mut game, P, "Bear Cub", Zone::Library);
    let top = put(&mut game, P, "Island", Zone::Library);
    let card = put(&mut game, P, "Write into Being", Zone::Hand);
    cast(&mut game, card, None);
    passes(&mut game);
    assert_eq!(
        game.observe(P).library_selection.unwrap().remaining.len(),
        2
    );
    assert!(game.observe(Q).library_selection.is_none());
    reject(&mut game, Action::FinishLibrarySelection);
    for (selected, other, name) in [(top, second, "Island"), (second, top, "Bear Cub")] {
        let mut branch = game.clone();
        act(&mut branch, Action::SelectLibrary { card: selected });
        act(&mut branch, Action::FinishLibrarySelection);
        let public = branch.observe(Q);
        assert_eq!(public.face_down_permanents[0].underlying, None);
        assert!(public.library_selection.is_none());
        assert_eq!(
            branch.observe(P).face_down_permanents[0].underlying,
            Card::from_name(name)
        );
        if selected == top {
            act(&mut branch, Action::OrderLibraryBottom { card: other });
            assert_eq!(branch.state.players[0].library.first(), Some(&other));
        } else {
            act(&mut branch, Action::FinishLibrarySelection);
            assert_eq!(branch.state.players[0].library.last(), Some(&other));
        }
        settle(&mut branch);
        assert_eq!(branch.object_view(other).zone, Zone::Library);
        assert_eq!(branch.state.players[0].library.len(), 9);
    }
}

#[test]
fn jeskai_infiltrator_needs_solitude_to_evade_and_shuffles_only_after_connecting() {
    let mut game = scenario(P);
    let monk = put(&mut game, P, "Jeskai Infiltrator", Zone::Battlefield);
    let top = put(&mut game, P, "Island", Zone::Library);
    let blocker = put(&mut game, Q, "Sibsig Host", Zone::Battlefield);
    let mut company = game.clone();
    put(&mut company, P, "Bear Cub", Zone::Battlefield);
    attack(&mut company, monk);
    passes(&mut company);
    act(
        &mut company,
        Action::Block {
            attacker: monk,
            blocker,
        },
    );
    act(&mut company, Action::FinishBlockers);
    passes(&mut company);
    assert!(company.observe(P).face_down_permanents.is_empty());
    assert_eq!(company.state.players[1].life, 20);

    attack(&mut game, monk);
    passes(&mut game);
    reject(
        &mut game,
        Action::Block {
            attacker: monk,
            blocker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    assert_eq!(game.state.players[1].life, 18);
    let mut blinked = game.clone();
    blinked.move_object(monk, Zone::Exile);
    blinked.move_object(monk, Zone::Battlefield);
    settle(&mut blinked);
    assert!(!blinked.is_face_down(blinked.object_ref(monk)));
    assert_eq!(blinked.observe(P).face_down_permanents.len(), 1);
    let before = game.state.rng;
    settle(&mut game);
    assert_ne!(game.state.rng, before);
    let public = game.observe(Q).face_down_permanents;
    assert_eq!(public.len(), 2);
    for row in public {
        assert_eq!(row.cause, FaceDownCause::Manifest);
        assert_eq!(row.underlying, None);
        assert!(![monk, top].contains(&row.object.card));
        assert_eq!(stats(&game, row.object.card), (2, 2));
        assert_eq!(game.keywords(row.object.card), Keywords::NONE);
    }
    let private = game.observe(P).face_down_permanents;
    for name in ["Jeskai Infiltrator", "Island"] {
        assert!(
            private
                .iter()
                .any(|row| row.underlying == Card::from_name(name))
        );
    }
}

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn hybrid_activation(game: &mut Game, card: CardId, cost: u16, payment: Mana) {
    game.state.players[0].mana = payment;
    act(game, activation(card));
    act(game, Action::ChooseActivationCost { cost });
    act(game, Action::PayCosts { payment });
    assert_eq!(game.state.players[0].mana, [0; 6]);
}

#[test]
fn soulfire_returns_only_the_next_eligible_spell_even_after_leaving_play() {
    for red in 0..=2 {
        let mut game = scenario(P);
        let master = play(&mut game, "Soulfire Grand Master", None);
        assert_eq!(stats(&game, master), (2, 2));
        assert!(game.keywords(master).contains(Keywords::LIFELINK));
        hybrid_activation(&mut game, master, red as u16, [0, 2 - red, 0, red, 0, 2]);
        settle(&mut game);
        if red == 1 {
            game.move_object(master, Zone::Hand);
        }
        game.state.players[0].mana = [8; 6];
        play(&mut game, "Bear Cub", None);
        let first = play(&mut game, "Shock", Some(Target::Player(Q)));
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        cast(&mut game, first, Some(Target::Player(Q)));
        settle(&mut game);
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(game.state.players[1].life, 16);
        assert_eq!(game.state.players[0].life, if red == 1 { 20 } else { 24 });
    }
}

#[test]
fn soulfire_grants_lifelink_to_a_sorcery_and_its_copy() {
    let mut game = scenario(P);
    play(&mut game, "Soulfire Grand Master", None);
    play(&mut game, "Doublecast", None);
    let target = put(&mut game, Q, "Sibsig Host", Zone::Battlefield);
    let second = put(&mut game, Q, "Sibsig Host", Zone::Battlefield);
    let spell = put(&mut game, P, "Bathe in Dragonfire", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    passes(&mut game);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(second),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.object_view(target).damage, 4);
    assert_eq!(game.object_view(second).damage, 4);
    assert_eq!(game.state.players[0].life, 28);
}

#[test]
fn channel_harm_prevents_each_hostile_hit_and_offers_separate_lifelinking_damage() {
    let mut game = scenario(P);
    let master = play(&mut game, "Soulfire Grand Master", None);
    let target = put(&mut game, Q, "Sibsig Host", Zone::Battlefield);
    let harm = play(&mut game, "Channel Harm", Some(Target::Card(target)));
    assert_eq!(game.object_view(harm).zone, Zone::Graveyard);
    for (victim, accept) in [(Target::Player(P), true), (Target::Card(master), false)] {
        let bolt = put(&mut game, Q, "Lightning Strike", Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, bolt, Some(victim));
        passes(&mut game);
        assert_eq!(game.actor(), Some(P));
        let hit = game.observe(P).replacement_choice.unwrap().damage.unwrap();
        assert_eq!(hit.target, Target::Card(target));
        assert_eq!(hit.source.object, harm);
        assert_eq!(hit.amount, 3);
        act(&mut game, Action::ChooseOptional { accept });
        settle(&mut game);
        assert_eq!(game.object_view(target).damage, 3);
        assert_eq!(game.state.players[0].life, 23);
        assert!(game.on_battlefield(master));
    }
    game.move_object(master, Zone::Hand);
    play(&mut game, "Shock", Some(Target::Player(P)));
    assert_eq!(game.state.players[0].life, 21);
    game.finish_cleanup();
    assert!(game.observe(P).prevention_damage_shields.is_empty());
}

#[test]
fn rally_returns_up_to_x_and_exiles_only_its_surviving_entries_at_our_next_upkeep() {
    for value in [0, 2] {
        let mut game = scenario(P);
        let zero = put(&mut game, P, "Ornithopter", Zone::Graveyard);
        let small = put(&mut game, P, "Aven Skirmisher", Zone::Graveyard);
        let cleric = put(&mut game, P, "Arashin Cleric", Zone::Graveyard);
        let too_big = put(&mut game, P, "Dragon Bell Monk", Zone::Graveyard);
        let card = put(&mut game, P, "Rally the Ancestors", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card });
        act(&mut game, Action::ChooseX { value });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        assert!(game.on_battlefield(zero));
        assert_eq!(game.on_battlefield(small), value == 2);
        assert_eq!(game.on_battlefield(cleric), value == 2);
        assert_eq!(game.state.players[0].life, if value == 2 { 23 } else { 20 });
        assert_eq!(game.object_view(too_big).zone, Zone::Graveyard);
        if value == 2 {
            game.move_object(small, Zone::Hand);
            game.move_object(small, Zone::Battlefield);
        }
        step(&mut game, Q, Step::Upkeep);
        assert!(game.state.stack.is_empty());
        step(&mut game, P, Step::Upkeep);
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
        assert_eq!(game.object_view(zero).zone, Zone::Exile);
        assert_eq!(
            game.object_view(cleric).zone,
            if value == 2 {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(game.on_battlefield(small), value == 2);
    }
}

#[test]
fn fascination_applies_the_chosen_x_and_destination_to_both_libraries() {
    for mode in [0, 1] {
        for value in [0, 3] {
            let mut game = scenario(P);
            let tops = [P, Q].map(|p| put(&mut game, p, "Bear Cub", Zone::Library));
            let card = put(&mut game, P, "Fascination", Zone::Hand);
            act(&mut game, Action::AnnounceCast { card });
            act(&mut game, Action::ChooseMode { mode });
            act(&mut game, Action::ChooseX { value });
            pay(&mut game);
            settle(&mut game);
            for (i, top) in tops.into_iter().enumerate() {
                let zone = if value == 0 {
                    Zone::Library
                } else if mode == 0 {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                };
                assert_eq!(game.object_view(top).zone, zone);
                assert_eq!(game.state.players[i].library.len(), 9 - value as usize);
                assert_eq!(
                    game.state.players[i].cards_drawn_this_turn,
                    if mode == 0 { u64::from(value) } else { 0 }
                );
            }
        }
    }
}

#[test]
fn neutralizing_blast_distinguishes_hybrid_and_copied_gold_spells_from_single_color_spells() {
    for name in ["Mind Stone", "Bear Cub", "Dryad Militant"] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        let answer = put(&mut game, Q, "Neutralizing Blast", Zone::Hand);
        if name == "Dryad Militant" {
            act(&mut game, Action::AnnounceCast { card });
            act(&mut game, Action::ChooseSpellCost { cost: 0 });
            pay(&mut game);
        } else {
            cast(&mut game, card, None);
        }
        act(&mut game, Action::Pass);
        if name == "Dryad Militant" {
            cast(&mut game, answer, Some(Target::Spell(card)));
            settle(&mut game);
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        } else {
            reject(&mut game, Action::AnnounceCast { card: answer });
        }
    }

    let mut game = scenario(P);
    play(&mut game, "Doublecast", None);
    put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let sustain = put(&mut game, P, "Harsh Sustenance", Zone::Hand);
    cast(&mut game, sustain, Some(Target::Player(Q)));
    passes(&mut game);
    act(&mut game, Action::FinishStackTargets);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let target = Target::Stack(copy.id);
    let blast = put(&mut game, Q, "Neutralizing Blast", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, blast, Some(target));
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 21);
    assert_eq!(game.state.players[1].life, 19);
}

fn delve(game: &mut Game, fuel: &[CardId]) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    act(game, Action::BeginDelve);
    act(game, Action::ChooseCastCost { clause: 0 });
    for &id in fuel {
        let object = game.object_ref(id);
        act(game, Action::ChooseDelver { object });
    }
    pay(game);
    assert!(
        fuel.iter()
            .all(|&id| game.object_view(id).zone == Zone::Exile)
    );
}

#[test]
fn rite_of_undoing_delves_for_four_and_checks_each_nonland_independently() {
    let mut game = scenario(P);
    let ally = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    game.change_controller(game.object_ref(ally), P);
    let foe = put(&mut game, Q, "Phyrexian Arena", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let fuel = ["Island", "Forest", "Mountain", "Swamp"]
        .map(|name| put(&mut game, P, name, Zone::Graveyard));
    let card = put(&mut game, P, "Rite of Undoing", Zone::Hand);
    game.state.players[0].mana = [0, 1, 0, 0, 0, 0];
    act(&mut game, Action::AnnounceCast { card });
    reject(&mut game, select(Target::Card(land)));
    reject(&mut game, select(Target::Card(foe)));
    act(&mut game, select(Target::Card(ally)));
    act(&mut game, select(Target::Card(foe)));
    delve(&mut game, &fuel);
    let mut partial = game.clone();
    partial.change_controller(partial.object_ref(foe), P);
    settle(&mut partial);
    assert_eq!(partial.object_view(ally).zone, Zone::Hand);
    assert!(partial.on_battlefield(foe));
    settle(&mut game);
    for id in [ally, foe] {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
        assert_eq!(game.object_view(id).owner, Q);
    }
}

#[test]
fn temporal_trespass_exiles_itself_only_as_it_grants_the_extra_turn() {
    let mut game = scenario(P);
    let fuel = [(); 8].map(|_| put(&mut game, P, "Island", Zone::Graveyard));
    let card = put(&mut game, P, "Temporal Trespass", Zone::Hand);
    game.state.players[0].mana = [0, 2, 0, 0, 0, 1];
    reject(&mut game, Action::AnnounceCast { card });
    game.state.players[0].mana = [0, 3, 0, 0, 0, 0];
    act(&mut game, Action::AnnounceCast { card });
    delve(&mut game, &fuel);
    let mut denied = game.clone();
    let counter = put(&mut denied, Q, "Negate", Zone::Hand);
    act(&mut denied, Action::Pass);
    cast(&mut denied, counter, Some(Target::Spell(card)));
    settle(&mut denied);
    assert_eq!(denied.object_view(card).zone, Zone::Graveyard);
    denied.finish_cleanup();
    assert_eq!(denied.state.active, Q);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    game.finish_cleanup();
    assert_eq!(game.state.active, P);
}

#[test]
fn shifting_loyalties_requires_one_shared_card_type_and_a_complete_exchange() {
    let mut game = scenario(P);
    let stone = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let construct = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, P, "Shifting Loyalties", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, select(Target::Card(stone)));
    reject(&mut game, select(Target::Card(bear)));
    act(&mut game, select(Target::Card(construct)));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    let mut absent = game.clone();
    absent.move_object(construct, Zone::Exile);
    settle(&mut absent);
    assert_eq!(absent.object_view(stone).controller, P);
    settle(&mut game);
    assert_eq!(game.object_view(stone).controller, Q);
    assert_eq!(game.object_view(construct).controller, P);
}

#[test]
fn supplant_form_returns_a_copy_to_hand_and_uses_its_last_copiable_values() {
    let mut game = scenario(Q);
    let original = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let mirror = put(&mut game, Q, "Mirror Image", Zone::Hand);
    cast(&mut game, mirror, None);
    passes(&mut game);
    let object = Some(game.object_ref(original));
    act(&mut game, Action::ChooseEntryCopy { object });
    game.add_counter(mirror, CounterKind::PlusOne, 2);
    assert_eq!(stats(&game, mirror), (5, 5));
    let spell = put(&mut game, P, "Supplant Form", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, spell, Some(Target::Card(mirror)));
    let mut illegal = game.clone();
    illegal.move_object(mirror, Zone::Exile);
    settle(&mut illegal);
    assert!(illegal.controlled_token_ids(P).next().is_none());
    settle(&mut game);
    assert_eq!(game.object_view(mirror).zone, Zone::Hand);
    assert_eq!(game.object_view(mirror).name, "Mirror Image");
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(game.object_view(tokens[0]).name, "Hill Giant");
    assert_eq!(stats(&game, tokens[0]), (3, 3));
}

#[test]
fn whisk_away_returns_an_attacker_or_blocker_to_its_owners_library_if_still_in_combat() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut game, P, "Whisk Away", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card });
    attack(&mut game, attacker);
    passes(&mut game);
    act(&mut game, Action::Block { attacker, blocker });
    act(&mut game, Action::FinishBlockers);
    game.state.players[0].mana = [0, 1, 0, 0, 0, 2];
    for (target, owner) in [(attacker, P), (blocker, Q)] {
        let mut branch = game.clone();
        cast(&mut branch, card, Some(Target::Card(target)));
        let mut lost = branch.clone();
        lost.remove_from_combat(target, lost.object_ref(target));
        settle(&mut lost);
        assert!(lost.on_battlefield(target));
        settle(&mut branch);
        assert_eq!(branch.top_library_card(owner), Some(target));
    }
}
