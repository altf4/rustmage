//! Public hand activation receipts and exact named prey counters.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const HUNTER: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::DEATHTOUCH,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::OwnTurn,
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[
            Instruction::RevealHandSourceCost,
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Prey,
                amount: 1,
            },
        ],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyOpposingCreaturesWithCounter(
            CounterKind::Prey,
        )],
    }],
    ..CardRules::EMPTY
};

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn target_and_pay(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

#[test]
fn exact_hand_reveal_and_repeatable_own_turn_markers_branch_from_legal_announcement() {
    let definition = Card::HillGiant;
    let _rules = fixture_rules::activate(&[(definition, &HUNTER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Hand);
    let exact = game.object_ref(source);
    let other_copy = spawn(&mut game, player, definition, Zone::Hand);
    let hidden = game.object_ref(other_copy);
    let first = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let announce = activate(source);

    let mut foreign_turn = game.clone();
    foreign_turn.state.active = player.other();
    reject(&mut foreign_turn, announce.clone());
    assert!(
        !foreign_turn
            .observe(player.other())
            .known_hand
            .contains(&exact)
    );

    let mut broke = game.clone();
    broke.state.players[player.index()].mana = [0; 6];
    reject(&mut broke, announce.clone());
    assert!(broke.observe(player.other()).known_hand.is_empty());

    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == announce)
        .unwrap();
    assert!(game.observe(player.other()).known_hand.is_empty());
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, announce.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert!(game.observe(player.other()).known_hand.contains(&exact));
    assert!(!game.observe(player.other()).known_hand.contains(&hidden));

    target_and_pay(&mut game, first);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    act(&mut game, announce);
    target_and_pay(&mut game, second);
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(game.state.players[player.index()].mana[2], 6);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::Prey), 1);
    assert_eq!(game.counter_count(second, CounterKind::Prey), 1);

    indexed.restore(&saved).unwrap();
    assert!(indexed.observe(player.other()).known_hand.is_empty());
    assert_eq!(indexed.counter_count(first, CounterKind::Prey), 0);
}

#[test]
fn prey_sweep_destroys_only_current_opposing_creatures_after_response() {
    let definition = Card::HillGiant;
    let _rules = fixture_rules::activate(&[(definition, &HUNTER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Hand);
    let prey = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let durable = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let stale = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    for (id, count) in [(prey, 2), (durable, 1), (stale, 1), (own, 1), (land, 1)] {
        game.add_counter(id, CounterKind::Prey, count);
    }
    let grantor = game.object_ref(durable);
    game.grant_keyword_effects(&[durable], grantor, Keywords::INDESTRUCTIBLE);

    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    game.move_object(stale, Zone::Hand);
    game.move_object(stale, Zone::Battlefield);
    assert_eq!(game.counter_count(stale, CounterKind::Prey), 0);
    settle(&mut game);
    assert_eq!(game.object_view(prey).zone, Zone::Graveyard);
    for unaffected in [own, land, stale, durable] {
        assert_eq!(game.object_view(unaffected).zone, Zone::Battlefield);
    }
}
