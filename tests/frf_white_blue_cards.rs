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
