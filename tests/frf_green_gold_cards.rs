//! Green and multicolor Fate Reforged cards.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn begin(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

fn attack(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn activate(game: &mut Game, source: CardId, slot: u16) {
    choose(game, |action| {
        matches!(action,
            Action::Activate { card, ability, .. } | Action::AnnounceActivate { card, ability, .. }
            if *card == source && *ability == slot
        )
    });
    if game.state.announcing.is_some() {
        pay(game);
    }
}

fn counters(game: &Game, card: CardId) -> u64 {
    game.counter_count(card, CounterKind::PlusOne)
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn turn_up(game: &mut Game, id: CardId) {
    let exact = game.object_ref(id);
    choose(
        game,
        |action| matches!(action, Action::BeginFaceUp { object, .. } if *object == exact),
    );
    choose(game, |action| matches!(action, Action::PayFaceUp { .. }));
    assert_eq!(game.object_ref(id), exact);
    assert!(!game.is_face_down(exact));
}

#[test]
fn abzan_beastmaster_draws_for_a_tie_gained_in_response_to_its_upkeep_trigger() {
    let mut game = scenario(P);
    put(&mut game, P, "Abzan Beastmaster", Zone::Battlefield);
    put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    begin(&mut game, Step::Upkeep);
    assert_eq!(game.state.stack.len(), 1);
    let mut losing = game.clone();
    settle(&mut losing);
    assert_eq!(losing.state.players[0].cards_drawn_this_turn, 0);
    let top = put(&mut game, P, "Bear Cub", Zone::Library);
    put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}

#[test]
fn arashin_war_beast_manifests_once_when_it_damages_two_blockers() {
    let mut game = scenario(P);
    let top = put(&mut game, P, "Hill Giant", Zone::Library);
    let attacker = put(&mut game, P, "Arashin War Beast", Zone::Battlefield);
    let a = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    attack(&mut game, &[attacker]);
    passes(&mut game);
    for blocker in [a, b] {
        act(&mut game, Action::Block { attacker, blocker });
    }
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    act(
        &mut game,
        Action::AssignDamage {
            target: Target::Card(a),
            amount: 3,
        },
    );
    if game.state.pending == Pending::Damage {
        act(
            &mut game,
            Action::AssignDamage {
                target: Target::Card(b),
                amount: 3,
            },
        );
    }
    for blocker in [a, b] {
        assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    }
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.observe(P).face_down_permanents.len(), 1);
    assert!(game.is_face_down(game.object_ref(top)));
    assert_eq!(stats(&game, top), (2, 2));
}

#[test]
fn formless_nurturing_and_wildcall_keep_the_manifest_counters_through_turn_up() {
    for (name, value, amount) in [
        ("Formless Nurturing", None, 1),
        ("Wildcall", Some(0), 0),
        ("Wildcall", Some(3), 3),
    ] {
        let mut game = scenario(Q);
        let top = put(&mut game, Q, "Hill Giant", Zone::Library);
        let card = put(&mut game, Q, name, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card });
        if let Some(value) = value {
            act(&mut game, Action::ChooseX { value });
        }
        pay(&mut game);
        settle(&mut game);
        let row = game.observe(P).face_down_permanents[0];
        assert_eq!(row.object, game.object_ref(top));
        assert_eq!(row.cause, FaceDownCause::Manifest);
        assert_eq!(row.underlying, None);
        assert_eq!(counters(&game, top), amount);
        let size = 2 + i128::from(amount);
        assert_eq!(stats(&game, top), (size, size));
        turn_up(&mut game, top);
        assert_eq!(stats(&game, top), (size + 1, size + 1));
        assert_eq!(counters(&game, top), amount);
    }
}

#[test]
fn temur_war_shaman_manifests_on_entry_then_offers_the_turned_creature_a_fight() {
    let mut game = scenario(P);
    let opponent = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let top = put(&mut game, P, "Hill Giant", Zone::Library);
    let shaman = put(&mut game, P, "Temur War Shaman", Zone::Hand);
    cast(&mut game, shaman, None);
    settle(&mut game);
    assert!(game.is_face_down(game.object_ref(top)));
    turn_up(&mut game, top);
    reject(&mut game, target(shaman));
    act(&mut game, target(opponent));
    let mut gone = game.clone();
    gone.move_object(top, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.object_view(opponent).damage, 0);
    passes(&mut game);
    for accept in [false, true] {
        let mut fork = game.clone();
        act(&mut fork, Action::ChooseOptional { accept });
        settle(&mut fork);
        assert_eq!(
            fork.object_view(opponent).damage,
            if accept { 3 } else { 0 }
        );
    }
}

#[test]
fn whisperwood_elemental_end_step_and_sacrifice_only_reward_the_face_up_nontokens() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Whisperwood Elemental", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let hidden = put(&mut game, P, "Hill Giant", Zone::Library);
    let token = game.create_token_batch_capture(P, Card::DrakeToken, 1, false, None, true)[0];
    begin(&mut game, Step::End);
    settle(&mut game);
    assert!(game.is_face_down(game.object_ref(hidden)));
    activate(&mut game, source, 0);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    settle(&mut game);
    let late = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let top = put(&mut game, P, "Shock", Zone::Library);
    let moves = game.move_objects_raw(&[bear, hidden, token.card, late], Zone::Graveyard);
    game.finish_zone_events(&moves, &[]);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert!(game.is_face_down(game.object_ref(top)));
    assert_eq!(game.observe(Q).face_down_permanents.len(), 1);
}

#[test]
fn sudden_reclamation_mills_four_before_a_mandatory_distinct_pair_from_the_whole_graveyard() {
    let mut game = scenario(P);
    let old = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let fifth = put(&mut game, P, "Aegis Turtle", Zone::Library);
    let other = put(&mut game, P, "Bear Cub", Zone::Library);
    let land = put(&mut game, P, "Mountain", Zone::Library);
    let another = put(&mut game, P, "Island", Zone::Library);
    let spell = put(&mut game, P, "Shock", Zone::Library);
    let source = put(&mut game, P, "Sudden Reclamation", Zone::Hand);
    cast(&mut game, source, None);
    passes(&mut game);
    assert_eq!(game.object_view(fifth).zone, Zone::Library);
    for card in [other, land, another, spell] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    let pick = |card| Action::SelectGraveyardReturn {
        object: game.object_ref(card),
    };
    let [first, wrong, second] = [old, other, land].map(pick);
    reject(&mut game, Action::FinishEffectChoice);
    act(&mut game, first);
    assert_eq!(game.object_view(old).zone, Zone::Graveyard);
    reject(&mut game, wrong);
    act(&mut game, second);
    settle(&mut game);
    for card in [old, land] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    for card in [source, other, another, spell] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn grim_contest_uses_both_current_toughness_values_and_requires_both_targets() {
    let mut game = scenario(P);
    let turtle = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut game, P, "Grim Contest", Zone::Hand);
    announce(&mut game, card, &[Target::Card(turtle), Target::Card(bear)]);
    let mut gone = game.clone();
    gone.move_object(bear, Zone::Exile);
    settle(&mut gone);
    assert_eq!(gone.object_view(turtle).damage, 0);
    game.set_counters(bear, Counters::of(CounterKind::PlusOne, 3));
    settle(&mut game);
    for card in [bear, turtle] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}
