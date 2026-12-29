//! Exact exile play and explicit graveyard-origin landfall permissions.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const EXPLORATION: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::LANDFALL,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                    result: LibraryExile::Link,
                },
                Instruction::GrantExiled(ExileGrant::play(ExileWindow::WhileExiled)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStepWithLinkedExile {
                step: TriggerStep::End,
                relation: CastRelation::You,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ReturnLinkedExileToGraveyardRememberCount,
                Instruction::DamagePlayers(PlayerSet::Opponent, AmountValue::MovedCount),
            ],
        },
    ],
    ..CardRules::EMPTY
};
const SHADE: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 2,
        }),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::YourTurn,
                event: &TriggerCondition::InterveningIf {
                    guard: StepGuard::SourceInYourGraveyard,
                    event: &TriggerCondition::LANDFALL,
                },
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantSourceGraveyardCast],
    }],
    ..CardRules::EMPTY
};
const MODAL_LAND: CardRules = CardRules {
    effect: Effect::Land,
    ..CardRules::EMPTY
};

fn enter_land(game: &mut Game, land: CardId, player: Player) {
    let mut movement = game.entry_move(land, Zone::Battlefield, false);
    movement.controller = player;
    game.stage_entries(vec![movement], None);
    game.advance_entries();
    game.prepare_triggers();
}

fn advance_to_next_main(game: &mut Game, player: Player) {
    for _ in 0..80 {
        if game.state.active == player && game.state.step == Step::Main1 {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("main phase did not start");
}

#[test]
fn exile_permissions_allow_paid_spells_and_modal_land_plays_after_the_source_leaves() {
    let source_definition = Card::from_name("Impact Tremors").unwrap();
    let modal_front = Card::from_name("Negate").unwrap();
    let modal_back = Card::from_name("Island").unwrap();
    let rules =
        fixture_rules::activate(&[(source_definition, &EXPLORATION), (modal_back, &MODAL_LAND)]);
    rules.pair_faces(modal_front, modal_back);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, source_definition, Zone::Battlefield);
    let spell = spawn(&mut game, player, Card::Shock, Zone::Library);
    let modal = spawn(&mut game, player, modal_front, Zone::Library);
    let unlinked = spawn(&mut game, player, Card::Forest, Zone::Exile);
    let land = spawn(&mut game, player, Card::Forest, Zone::Hand);
    let second_land = spawn(&mut game, player, Card::Forest, Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    settle(&mut game);
    assert_eq!(game.object_view(modal).zone, Zone::Exile);
    let back_play = Action::PlayLandBack { card: modal };
    reject(&mut game, back_play.clone());

    enter_land(&mut game, second_land, player);
    assert_eq!(game.state.stack.len(), 1);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.exile_permissions.len(), 2);
    for (id, card) in [(modal, modal_front), (spell, Card::Shock)] {
        assert!(game.state.exile_permissions.iter().any(|permission| {
            permission.object == game.object_ref(id)
                && permission.player == player
                && permission.expiry == ExilePlayExpiry::WhileExiled
        }));
        assert!(game.observe(opponent).objects.iter().any(|object| {
            object.id == id && object.zone == Zone::Exile && object.card == card
        }));
    }

    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    reject(&mut game, back_play.clone());
    act(&mut game, Action::AnnounceExile { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 2);
    assert_eq!(game.state.exile_permissions.len(), 1);

    advance_to_next_main(&mut game, player);
    let mut wrong_step = game.clone();
    wrong_step.begin_step(Step::End);
    wrong_step.give_priority();
    reject(&mut wrong_step, back_play.clone());
    reject(&mut game, Action::PlayLand { card: unlinked });
    let before = game.snapshot();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|action| action == &back_play)
        .unwrap();
    assert_eq!(
        indexed.apply_index(opponent, indexed.revision(), index),
        Err(Error::WrongActor)
    );
    assert_eq!(indexed.snapshot(), before);
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, back_play);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    assert_eq!(game.object_view(modal).zone, Zone::Battlefield);
    assert_eq!(game.object_view(modal).card, modal_back);
    assert!(game.state.exile_permissions.is_empty());
}

#[test]
fn cleanup_uses_the_old_cohort_and_counts_actual_moves_to_owners_graveyards() {
    let source_definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(source_definition, &EXPLORATION)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, source_definition, Zone::Battlefield);
    let old_source = game.object_ref(source);
    let diverted = spawn(&mut game, player, Card::Shock, Zone::Exile);
    let moved = spawn(&mut game, opponent, Card::Shock, Zone::Exile);
    let wrong_origin = spawn(&mut game, opponent, Card::Shock, Zone::Exile);
    let later = spawn(&mut game, opponent, Card::Shock, Zone::Exile);
    let played = spawn(&mut game, opponent, Card::Shock, Zone::Exile);
    put(
        &mut game,
        opponent,
        "Leyline of the Void",
        Zone::Battlefield,
    );
    for exiled in [diverted, moved, played] {
        game.link_exile_to_ability(old_source, None, game.object_ref(exiled));
    }
    game.link_exile_to_ability(old_source, Some(31), game.object_ref(wrong_origin));

    let mut opposing_end_step = game.clone();
    opposing_end_step.state.active = opponent;
    opposing_end_step.begin_step(Step::End);
    opposing_end_step.prepare_triggers();
    assert!(opposing_end_step.state.stack.is_empty());
    let mut unrelated_only = game.clone();
    for exiled in [diverted, moved, played] {
        unrelated_only.move_object(exiled, Zone::Hand);
    }
    unrelated_only.begin_step(Step::End);
    unrelated_only.prepare_triggers();
    assert!(unrelated_only.state.stack.is_empty());

    game.begin_step(Step::End);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);

    let mut empty = game.clone();
    for exiled in [diverted, moved, played] {
        empty.move_object(exiled, Zone::Hand);
        empty.move_object(exiled, Zone::Exile);
    }
    settle(&mut empty);
    assert_eq!(empty.state.players[opponent.index()].life, STARTING_LIFE);

    game.move_object(played, Zone::Hand);
    game.move_object(source, Zone::Hand);
    game.move_object(source, Zone::Battlefield);
    assert_ne!(game.object_ref(source), old_source);
    game.link_exile_to_ability(game.object_ref(source), None, game.object_ref(later));
    settle(&mut game);
    for exiled in [diverted, wrong_origin, later] {
        assert_eq!(game.object_view(exiled).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(played).zone, Zone::Hand);
    assert_eq!(game.object_view(moved).zone, Zone::Graveyard);
    assert_eq!(game.object_view(moved).owner, opponent);
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 1);
}

#[test]
fn graveyard_landfall_grants_a_private_paid_cast_for_one_incarnation_this_turn() {
    let shade = Card::from_name("Burglar Rat").unwrap();
    let _rules = fixture_rules::activate(&[(shade, &SHADE)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, shade, Zone::Graveyard);
    let other_source = spawn(&mut game, opponent, shade, Zone::Graveyard);
    let late_source = spawn(&mut game, player, shade, Zone::Hand);
    let land = spawn(&mut game, player, Card::Forest, Zone::Hand);
    let announce = Action::AnnounceCast { card: source };
    reject(&mut game, announce.clone());

    let mut off_turn = game.clone();
    off_turn.state.active = opponent;
    enter_land(&mut off_turn, land, player);
    assert!(off_turn.state.stack.is_empty());
    assert!(
        off_turn
            .observe(player)
            .graveyard_cast_permissions
            .is_empty()
    );

    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.state.stack.len(), 1);
    game.move_object(late_source, Zone::Graveyard);

    let mut returned = game.clone();
    returned.move_object(source, Zone::Exile);
    returned.move_object(source, Zone::Graveyard);
    assert_ne!(returned.object_ref(source), game.object_ref(source));
    settle(&mut returned);
    reject(&mut returned, announce.clone());

    settle(&mut game);
    assert_eq!(
        game.observe(player).graveyard_cast_permissions,
        [GraveyardCastPermissionView {
            object: game.object_ref(source),
            player,
            kind: GraveyardCastKind::SelfCast,
            expires_turn: Some(game.state.turn),
        }],
    );
    assert!(game.observe(opponent).graveyard_cast_permissions.is_empty());
    for card in [other_source, late_source] {
        reject(&mut game, Action::AnnounceCast { card });
    }

    let mut expired = game.clone();
    expired.begin_step(Step::End);
    expired.give_priority();
    reject(&mut expired, announce.clone());
    advance_to_next_main(&mut expired, player);
    assert!(
        expired
            .observe(player)
            .graveyard_cast_permissions
            .is_empty()
    );
    reject(&mut expired, announce.clone());

    game.state.players[player.index()].mana = [0, 0, 2, 0, 0, 3];
    act(&mut game, announce.clone());
    act(&mut game, Action::ChooseKicker { pay: true });
    pay(&mut game);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.origin, Zone::Graveyard);
    assert_eq!(cast.kicker, Some(true));
    settle(&mut game);
    let entered = game.object_view(source);
    assert_eq!(entered.zone, Zone::Battlefield);
    assert_eq!(entered.counters.plus_one, 2);
    game.move_object(source, Zone::Graveyard);
    reject(&mut game, announce);
}
