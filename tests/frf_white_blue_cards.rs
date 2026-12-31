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
fn rite_of_undoing_returns_the_aura_and_blanked_creature_together() {
    let mut game = scenario(P);
    let mender = put(&mut game, Q, "Circuit Mender", Zone::Battlefield);
    let aura = play(&mut game, "Witness Protection", Some(Target::Card(mender)));
    assert_eq!(stats(&game, mender), (1, 1));
    let card = put(&mut game, P, "Rite of Undoing", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card });
    act(&mut game, select(Target::Card(aura)));
    act(&mut game, select(Target::Card(mender)));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);

    let mut partial = game.clone();
    partial.move_object(aura, Zone::Exile);
    settle(&mut partial);
    assert_eq!(partial.object_view(aura).zone, Zone::Exile);
    assert_eq!(partial.object_view(mender).zone, Zone::Hand);
    assert_eq!(partial.state.players[1].cards_drawn_this_turn, 1);

    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Hand);
    assert_eq!(game.object_view(mender).zone, Zone::Hand);
    assert_eq!(game.state.players[1].cards_drawn_this_turn, 0);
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

fn siege(game: &mut Game, name: &str, mode: u16) {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, None);
    passes(game);
    act(
        game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::NamedMode(mode),
        },
    );
    settle(game);
    assert_eq!(
        game.object_view(card).entry_choice,
        Some(EntryChoiceValue::NamedMode(mode))
    );
}

fn target(game: &mut Game, victim: Target) {
    act(game, select(victim));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn citadel_siege_modes_trigger_only_in_the_right_combat_and_recheck_control() {
    for (mode, active) in [(0, P), (1, Q)] {
        let mut game = scenario(P);
        let right = put(&mut game, active, "Sibsig Host", Zone::Battlefield);
        let wrong = put(&mut game, active.other(), "Bear Cub", Zone::Battlefield);
        siege(&mut game, "Citadel Siege", mode);
        step(&mut game, active.other(), Step::BeginCombat);
        assert!(game.state.stack.is_empty());
        for combat in 1..=2 {
            step(&mut game, active, Step::BeginCombat);
            reject(&mut game, select(Target::Card(wrong)));
            target(&mut game, Target::Card(right));
            let mut lost = game.clone();
            lost.change_controller(lost.object_ref(right), active.other());
            settle(&mut lost);
            assert_eq!(
                lost.counter_count(right, CounterKind::PlusOne),
                game.counter_count(right, CounterKind::PlusOne)
            );
            assert!(!lost.object_view(right).tapped);
            settle(&mut game);
            assert_eq!(
                game.counter_count(right, CounterKind::PlusOne),
                if mode == 0 { 2 * combat } else { 0 }
            );
            assert_eq!(game.object_view(right).tapped, mode == 1);
            game.state.objects[right as usize].tapped = false;
        }
    }
}

#[test]
fn monastery_siege_khans_draws_after_the_turn_draw_then_requires_a_private_discard() {
    let mut game = scenario(P);
    siege(&mut game, "Monastery Siege", 0);
    let extra = put(&mut game, P, "Island", Zone::Library);
    let normal = put(&mut game, P, "Bear Cub", Zone::Library);
    step(&mut game, P, Step::Upkeep);
    passes(&mut game);
    assert_eq!(game.object_view(normal).zone, Zone::Hand);
    assert_eq!(game.object_view(extra).zone, Zone::Library);
    passes(&mut game);
    assert_eq!(game.object_view(extra).zone, Zone::Hand);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 2);
    assert!(
        game.observe(Q)
            .objects
            .iter()
            .all(|row| ![normal, extra].contains(&row.id))
    );
    reject(&mut game, Action::Pass);
    act(&mut game, Action::Discard { card: extra });
    settle(&mut game);
    assert_eq!(game.object_view(extra).zone, Zone::Graveyard);
    assert_eq!(game.object_view(normal).zone, Zone::Hand);
    step(&mut game, Q, Step::Draw);
    assert!(game.state.stack.is_empty());
}

#[test]
fn monastery_siege_dragons_taxes_a_spell_once_for_both_protected_targets() {
    let mut game = scenario(P);
    siege(&mut game, "Monastery Siege", 1);
    let host = put(&mut game, P, "Sibsig Host", Zone::Battlefield);
    let card = put(&mut game, Q, "Cunning Strike", Zone::Hand);
    act(&mut game, Action::Pass);
    game.state.players[1].mana = [0, 1, 0, 1, 0, 4];
    reject(&mut game, Action::AnnounceCast { card });
    game.state.players[1].mana[5] += 1;
    announce(&mut game, card, &[Target::Card(host), Target::Player(P)]);
    assert_eq!(game.state.players[1].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(host).damage, 2);
    assert_eq!(game.state.players[0].life, 18);
    assert_eq!(game.state.players[1].cards_drawn_this_turn, 1);
}

fn trapper(game: &mut Game, source: CardId, victim: CardId) {
    act(game, activation(source));
    target(game, Target::Card(victim));
    pay(game);
}

#[test]
fn frost_walker_sacrifices_before_targeting_spells_and_abilities_resolve() {
    let mut game = scenario(P);
    let walker = play(&mut game, "Frost Walker", None);
    assert_eq!(stats(&game, walker), (4, 1));
    let mut spell = game.clone();
    let refocus = put(&mut spell, P, "Refocus", Zone::Hand);
    cast(&mut spell, refocus, Some(Target::Card(walker)));
    assert_eq!(spell.state.stack.len(), 2);
    passes(&mut spell);
    assert_eq!(spell.object_view(walker).zone, Zone::Graveyard);
    settle(&mut spell);
    assert_eq!(spell.state.players[0].cards_drawn_this_turn, 0);

    let source = put(&mut game, Q, "Benalish Trapper", Zone::Battlefield);
    act(&mut game, Action::Pass);
    trapper(&mut game, source, walker);
    assert_eq!(game.state.stack.len(), 2);
    let mut blinked = game.clone();
    blinked.move_object(walker, Zone::Exile);
    blinked.move_object(walker, Zone::Battlefield);
    settle(&mut blinked);
    assert!(blinked.on_battlefield(walker));
    assert!(!blinked.object_view(walker).tapped);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
}

#[test]
fn wardscale_dragon_restricts_defender_spells_but_allows_activated_abilities() {
    let mut game = scenario(P);
    let dragon = put(&mut game, P, "Wardscale Dragon", Zone::Battlefield);
    let caster = put(&mut game, Q, "Benalish Trapper", Zone::Battlefield);
    let instant = put(&mut game, Q, "Shock", Zone::Hand);
    let flashback = put(&mut game, Q, "Think Twice", Zone::Graveyard);
    assert!(game.keywords(dragon).contains(Keywords::FLYING));
    assert_eq!(stats(&game, dragon), (4, 4));
    attack(&mut game, dragon);
    game.state.players[1].mana = [8; 6];
    act(&mut game, Action::Pass);
    assert!(game.observe(Q).casting_prohibited);
    reject(&mut game, Action::AnnounceCast { card: instant });
    reject(&mut game, Action::AnnounceFlashback { card: flashback });
    let mut activated = game.clone();
    trapper(&mut activated, caster, dragon);
    settle(&mut activated);
    assert!(activated.object_view(caster).tapped);
    game.remove_from_combat(dragon, game.object_ref(dragon));
    assert!(!game.observe(Q).casting_prohibited);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceFlashback { card: flashback })
    );
    cast(&mut game, instant, Some(Target::Card(dragon)));
    settle(&mut game);
    assert_eq!(game.object_view(dragon).damage, 2);
}

#[test]
fn mindscour_dragon_can_mill_either_player_after_hitting_an_opponent() {
    let mut game = scenario(P);
    let dragon = put(&mut game, P, "Mindscour Dragon", Zone::Battlefield);
    assert!(game.keywords(dragon).contains(Keywords::FLYING));
    attack(&mut game, dragon);
    connect(&mut game);
    assert_eq!(game.state.players[1].life, 16);
    for victim in [P, Q] {
        let mut branch = game.clone();
        let library = branch.state.players[victim.index()].library.clone();
        target(&mut branch, Target::Player(victim));
        settle(&mut branch);
        assert_eq!(branch.state.players[victim.index()].library.len(), 4);
        assert_eq!(
            branch.state.players[victim.other().index()].library.len(),
            8
        );
        assert!(
            library
                .iter()
                .rev()
                .take(4)
                .all(|&id| branch.object_view(id).zone == Zone::Graveyard)
        );
    }
}

#[test]
fn marang_river_prowler_requires_a_live_black_or_green_permanent_for_a_normal_graveyard_cast() {
    for name in ["Phyrexian Arena", "Bear Cub"] {
        let mut game = scenario(P);
        let card = put(&mut game, P, "Marang River Prowler", Zone::Graveyard);
        let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        put(&mut game, P, "Swamp", Zone::Battlefield);
        reject(&mut game, Action::AnnounceCast { card });
        let enabler = put(&mut game, P, name, Zone::Battlefield);
        let mut lost = game.clone();
        lost.move_object(enabler, Zone::Hand);
        reject(&mut lost, Action::AnnounceCast { card });
        game.state.players[0].mana = [0, 1, 0, 0, 0, 1];
        // Swamp can pay generic mana, but cannot replace the blue symbol.
        let mut unpaid = game.clone();
        unpaid.state.players[0].mana = [0, 0, 0, 0, 0, 2];
        reject(&mut unpaid, Action::AnnounceCast { card });
        game.state.players[0].mana[5] += 1;
        cast(&mut game, card, None);
        settle(&mut game);
        assert_eq!(game.state.players[0].mana, [0; 6]);
        assert_eq!(stats(&game, card), (2, 1));
        assert!(!game.can_block_pair(enemy, card));
        game.state.active = Q;
        assert!(!game.can_block_pair(card, enemy));
    }
}

#[test]
fn torrent_elemental_returns_from_delve_only_at_sorcery_speed_and_taps_the_defending_team() {
    let mut game = scenario(P);
    let elemental = put(&mut game, P, "Torrent Elemental", Zone::Graveyard);
    let fuel = [
        elemental,
        put(&mut game, P, "Island", Zone::Graveyard),
        put(&mut game, P, "Swamp", Zone::Graveyard),
        put(&mut game, P, "Forest", Zone::Graveyard),
    ];
    let card = put(&mut game, P, "Will of the Naga", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card });
    delve(&mut game, &fuel);
    reject(&mut game, activation(elemental));
    settle(&mut game);
    for green in 0..=2 {
        let mut branch = game.clone();
        hybrid_activation(
            &mut branch,
            elemental,
            green as u16,
            [0, 0, 2 - green, 0, green, 3],
        );
        settle(&mut branch);
        assert!(branch.object_view(elemental).tapped);
        assert_eq!(stats(&branch, elemental), (3, 5));
        assert!(branch.keywords(elemental).contains(Keywords::FLYING));
        branch.state.objects[elemental as usize].tapped = false;
        branch.state.objects[elemental as usize].summoning_sick = false;
        let ally = put(&mut branch, P, "Bear Cub", Zone::Battlefield);
        let first = put(&mut branch, Q, "Slippery Bogle", Zone::Battlefield);
        let land = put(&mut branch, Q, "Forest", Zone::Battlefield);
        attack(&mut branch, elemental);
        let late = put(&mut branch, Q, "Hill Giant", Zone::Battlefield);
        settle(&mut branch);
        assert!(branch.object_view(first).tapped);
        assert!(branch.object_view(late).tapped);
        assert!(!branch.object_view(ally).tapped);
        assert!(!branch.object_view(land).tapped);
    }
}

fn cast_with_prowess_and_target(game: &mut Game, recipient: CardId) {
    let spell = put(game, P, "Shock", Zone::Hand);
    cast(game, spell, Some(Target::Player(Q)));
    for _ in 0..5 {
        if game.state.pending == Pending::Priority {
            break;
        }
        choose(game, |a| {
            matches!(a, Action::PutTrigger { .. } | Action::FinishTargets)
                || *a == select(Target::Card(recipient))
        });
    }
    assert_eq!(game.state.stack.len(), 3);
}

#[test]
fn mistfire_adept_and_shu_yun_keep_prowess_even_if_the_separate_target_leaves() {
    for (name, toughness) in [("Mistfire Adept", 3), ("Shu Yun, the Silent Tempest", 2)] {
        let mut game = scenario(P);
        let monk = play(&mut game, name, None);
        let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        play(&mut game, "Aven Skirmisher", None);
        assert_eq!(stats(&game, monk), (3, toughness));
        cast_with_prowess_and_target(&mut game, enemy);
        let mut gone = game.clone();
        gone.move_object(enemy, Zone::Hand);
        settle(&mut gone);
        assert_eq!(stats(&gone, monk), (4, toughness + 1));
        if name == "Mistfire Adept" {
            settle(&mut game);
            assert_eq!(game.keywords(enemy), Keywords::FLYING);
        } else {
            for _ in 0..4 {
                if matches!(game.state.pending, Pending::ResolutionMana { .. }) {
                    break;
                }
                act(&mut game, Action::Pass);
            }
            let mut declined = game.clone();
            act(&mut declined, Action::DeclineResolutionMana);
            settle(&mut declined);
            assert_eq!(declined.keywords(enemy), Keywords::NONE);
            assert_eq!(stats(&declined, monk), (4, 3));
            reject(
                &mut game,
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, 2],
                },
            );
            for red in 0..=2 {
                let mut paid = game.clone();
                let payment = [2 - red, 0, 0, red, 0, 0];
                act(&mut paid, Action::PayResolutionMana { payment });
                settle(&mut paid);
                assert_eq!(paid.keywords(enemy), Keywords::DOUBLE_STRIKE);
                assert_eq!(stats(&paid, monk), (4, 3));
                paid.finish_cleanup();
                assert_eq!(paid.keywords(enemy), Keywords::NONE);
            }
            continue;
        }
        assert_eq!(stats(&game, monk), (4, 4));
        game.finish_cleanup();
        assert_eq!(stats(&game, monk), (3, 3));
        assert_eq!(game.keywords(enemy), Keywords::NONE);
    }
}

#[test]
fn sage_eye_avengers_compare_power_on_resolution_including_prowess_and_departure() {
    let mut game = scenario(P);
    let avengers = put(&mut game, P, "Sage-Eye Avengers", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Gore Swine", Zone::Battlefield);
    attack(&mut game, avengers);
    target(&mut game, Target::Card(enemy));
    let mut tie = game.clone();
    settle(&mut tie);
    assert!(tie.on_battlefield(enemy));

    game.state.players[0].mana = [0, 1, 0, 0, 0, 1];
    let spell = put(&mut game, P, "Refocus", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(avengers)));
    passes(&mut game);
    assert_eq!(stats(&game, avengers), (5, 6));
    passes(&mut game);
    game.move_object(avengers, Zone::Hand);
    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert!(decline.on_battlefield(enemy));
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Hand);
}
