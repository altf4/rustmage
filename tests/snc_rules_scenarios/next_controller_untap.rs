//! The exact next untap restriction follows the recipient's current controller.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE));
const LOCK: CardRules = CardRules {
    effect: Effect::Spell(
        TARGET,
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventNextControllerUntap(Subject::Targets),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
const UNTAP: CardRules = CardRules {
    effect: Effect::Spell(TARGET, &[Instruction::Untap(Subject::Targets)]),
    ..CardRules::EMPTY
};

fn cast_effect(game: &mut Game, definition: Card, target: CardId) {
    let player = game.actor().unwrap();
    let spell = spawn(game, player, definition, Zone::Hand);
    cast(game, spell, Some(Target::Card(target)));
    settle(game);
}

fn next_turn(game: &mut Game) {
    game.state.step = Step::End;
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn overlapping_locks_follow_control_and_apply_before_stun_at_the_same_step() {
    let freeze = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(freeze, &LOCK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let locked = game.object_ref(card);
    game.state.objects[card as usize].tapped = true;
    game.add_counter(card, CounterKind::Stun, 1);
    cast_effect(&mut game, freeze, card);
    cast_effect(&mut game, freeze, card);
    assert_eq!(game.observe(player).next_controller_untap_locks, [locked]);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);

    game.record_control(locked, player, None);
    next_turn(&mut game);
    assert_eq!(game.state.active, player.other());
    assert_eq!(game.observe(player).next_controller_untap_locks, [locked]);
    assert_eq!(game.counter_count(card, CounterKind::Stun), 1);

    next_turn(&mut game);
    assert_eq!(game.state.active, player);
    assert!(game.object_view(card).tapped);
    assert_eq!(game.counter_count(card, CounterKind::Stun), 1);
    assert!(game.observe(player).next_controller_untap_locks.is_empty());

    next_turn(&mut game);
    next_turn(&mut game);
    assert!(game.object_view(card).tapped);
    assert_eq!(game.counter_count(card, CounterKind::Stun), 0);
    next_turn(&mut game);
    next_turn(&mut game);
    assert!(!game.object_view(card).tapped);
}

#[test]
fn an_effect_can_untap_the_recipient_and_a_new_incarnation_drops_the_lock() {
    let freeze = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(freeze, &LOCK), (Card::Shock, &UNTAP)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast_effect(&mut game, freeze, card);
    let locked = game.object_ref(card);
    assert!(game.object_view(card).tapped);

    let old = game.snapshot();
    let mut blinked = game.clone();
    blinked.move_object(card, Zone::Exile);
    blinked.move_object(card, Zone::Battlefield);
    assert_ne!(blinked.object_ref(card), locked);
    assert!(
        blinked
            .observe(player)
            .next_controller_untap_locks
            .is_empty()
    );
    assert_eq!(game.snapshot(), old);

    cast_effect(&mut game, Card::Shock, card);
    assert!(!game.object_view(card).tapped);
    assert_eq!(game.observe(player).next_controller_untap_locks, [locked]);
    game.state.step = Step::End;
    act(&mut game, Action::Pass);
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player.other(), revision, index)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert!(game.observe(player).next_controller_untap_locks.is_empty());
    assert!(!game.object_view(card).tapped);
}

#[test]
fn multiple_steps_follow_the_controller_and_overlap_in_parallel() {
    const LONG: CardRules = CardRules {
        effect: Effect::Spell(
            TARGET,
            &[
                Instruction::Tap(Subject::Targets),
                Instruction::PreventControllerUntaps {
                    subject: Subject::Targets,
                    steps: 2,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let freeze = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(freeze, &LONG), (Card::Shock, &LOCK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let card = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let object = g.object_ref(card);
    for spell in [freeze, freeze, Card::Shock] {
        cast_effect(&mut g, spell, card);
    }
    assert_eq!(g.observe(p).next_controller_untap_locks, [object, object]);
    let mut blink = g.clone();
    blink.move_object(card, Zone::Exile);
    assert!(blink.observe(p).next_controller_untap_locks.is_empty());
    next_turn(&mut g);
    assert_eq!(g.observe(p).next_controller_untap_locks, [object]);
    assert!(g.object_view(card).tapped);
    g.record_control(object, p, None);
    next_turn(&mut g);
    assert!(g.observe(p).next_controller_untap_locks.is_empty());
    assert!(g.object_view(card).tapped);
    next_turn(&mut g);
    next_turn(&mut g);
    assert!(!g.object_view(card).tapped);
}
