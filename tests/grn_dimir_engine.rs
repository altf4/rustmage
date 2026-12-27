//! Owned casting and graveyard interactions shared by Guilds of Ravnica cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const PRINTED_JUMP_START: CardExtras = CardExtras {
    jump_start: true,
    ..CardExtras::EMPTY
};

const JUMP_START_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[Instruction::Damage(2)],
    ),
    extras: &PRINTED_JUMP_START,
    ..CardRules::EMPTY
};

const JUMP_START_DRAW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    extras: &PRINTED_JUMP_START,
    ..CardRules::EMPTY
};

fn jump_start(game: &Game, card: CardId, face: CastFace) -> Action {
    Action::AnnounceJumpStart {
        object: game.object_ref(card),
        face,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

fn advance_cast_costs(game: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..16 {
        if goal(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::PayCosts { .. }
                    | Action::FinishTargets
                    | Action::BeginOrderedCosts
                    | Action::ChooseCastCost { .. }
                    | Action::ChooseSpellCost { .. }
            )
        });
    }
    panic!("the owned cast did not reach its next decision");
}

#[test]
fn printed_jump_start_discards_privately_without_an_external_grant() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &JUMP_START_DAMAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let spell = spawn(&mut game, player, Card::Shock, Zone::Graveyard);
    let foreign = spawn(&mut game, opponent, Card::Shock, Zone::Graveyard);
    act(&mut game, Action::Pass);
    let announce = jump_start(&game, spell, CastFace::Normal);
    reject(&mut game, announce.clone());
    let foreign_cast = jump_start(&game, foreign, CastFace::Normal);
    reject(&mut game, foreign_cast);
    let discard = put(&mut game, player, "Forest", Zone::Hand);
    let other = put(&mut game, player, "Island", Zone::Hand);
    let counter = put(&mut game, opponent, "Cancel", Zone::Hand);
    act(&mut game, announce);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    advance_cast_costs(&mut game, |game| {
        game.state.announcing.as_ref().is_some_and(|announcement| {
            matches!(game.state.pending, Pending::AdditionalCost { .. })
                && matches!(
                    announcement
                        .cast_costs
                        .as_ref()
                        .and_then(|costs| costs.active_clause()),
                    Some(CastCostClause::OriginDiscard(_))
                )
        })
    });
    assert!(
        game.observe(opponent)
            .objects
            .iter()
            .all(|object| object.id != discard && object.id != other)
    );
    let payment = Action::ChooseAdditionalCost {
        object: game.object_ref(discard),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == payment)
        .unwrap();
    let mut indexed = game.clone();
    let mut stopped = game.clone();
    let revision = game.revision();
    act(&mut game, payment.clone());
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    advance_cast_costs(&mut game, |game| game.state.pending == Pending::Priority);
    act(&mut stopped, payment);
    advance_cast_costs(&mut stopped, |game| game.state.pending == Pending::Priority);
    if stopped.actor() == Some(player) {
        act(&mut stopped, Action::Pass);
    }
    cast(&mut stopped, counter, Some(Target::Spell(spell)));
    settle(&mut stopped);
    assert_eq!(stopped.object_view(spell).zone, Zone::Exile);
    assert_eq!(stopped.state.players[opponent.index()].life, 20);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other).zone, Zone::Hand);
    assert_eq!(game.state.players[opponent.index()].life, 18);

    let mut hand_cast = scenario(player);
    let ordinary = spawn(&mut hand_cast, player, Card::Shock, Zone::Hand);
    cast(&mut hand_cast, ordinary, Some(Target::Player(opponent)));
    settle(&mut hand_cast);
    assert_eq!(hand_cast.object_view(ordinary).zone, Zone::Graveyard);
}

#[test]
fn a_printed_jump_start_permission_belongs_to_the_exact_spell_face() {
    const SPLIT: Card = Card::from_catalogue_id(2879); // Murder.
    const LEFT: Card = Card::from_catalogue_id(3027); // Opt.
    const RIGHT: Card = Card::from_catalogue_id(5095); // Witch’s Mark.
    const SPLIT_RULES: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[]),
        extras: &CardExtras {
            split_faces: Some([LEFT, RIGHT]),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(SPLIT, &SPLIT_RULES), (LEFT, &JUMP_START_DRAW)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, SPLIT, Zone::Graveyard);
    put(&mut game, player, "Forest", Zone::Hand);
    let chosen = jump_start(&game, spell, CastFace::SplitLeft);
    assert!(game.legal_actions().contains(&chosen));
    let wrong = jump_start(&game, spell, CastFace::SplitRight);
    reject(&mut game, wrong);
    assert!(!RIGHT.printed_jump_start());
    act(&mut game, chosen);
    let announcement = game.state.announcing.as_ref().unwrap();
    assert_eq!(announcement.item.source_identity().unwrap().1, LEFT);
}

const MILL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Mill(
            PlayerSet::Controller,
            MillAmount::Fixed(1),
        )],
    ),
    ..CardRules::EMPTY
};
const SELF_MILLED: TriggerCondition = TriggerCondition::InZone {
    zone: TargetZone::Graveyard,
    event: &TriggerCondition::SelfEntersGraveyardFromLibrary,
};
const MAY_RETURN_IF_MILLED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: SELF_MILLED,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfSourceInZone {
                zone: TargetZone::Graveyard,
                skip: 1,
            },
            Instruction::ReturnSourceToBattlefield { tapped: false },
        ],
    }],
    ..CardRules::EMPTY
};
const MAY_EXILE_IF_MILLED: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    triggers: &[TriggeredAbility {
        condition: SELF_MILLED,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfSourceInZone {
                zone: TargetZone::Graveyard,
                skip: 3,
            },
            Instruction::ExileSourceFromZoneOrSkip {
                zone: TargetZone::Graveyard,
                skip: 2,
            },
            Instruction::DamagePlayers(PlayerSet::Opponent, 3),
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn self_library_graveyard_trigger_binds_the_exact_destination_card() {
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &MILL),
        (Card::GrizzlyBears, &MAY_RETURN_IF_MILLED),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let previously_in_hand = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    game.move_object(previously_in_hand, Zone::Graveyard);
    assert!(game.state.pending_triggers.is_empty());
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Library);
    let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    let mut redirected = game.clone();
    put(
        &mut redirected,
        player.other(),
        "Rest in Peace",
        Zone::Battlefield,
    );
    cast(&mut redirected, spell, None);
    settle(&mut redirected);
    assert_eq!(redirected.object_view(source).zone, Zone::Exile);

    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    let reference = game.object_ref(source);
    assert_eq!(
        game.state.stack.last().unwrap().source().unwrap().object,
        reference
    );

    let mut stale = game.clone();
    stale.move_object(source, Zone::Exile);
    stale.move_object(source, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
    assert_ne!(stale.object_ref(source), reference);

    pass_pair(&mut game);
    let accept = Action::ChooseOptional { accept: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == accept)
        .unwrap();
    let mut indexed = game.clone();
    let revision = game.revision();
    act(&mut game, accept);
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(previously_in_hand).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
}

#[test]
fn optional_self_exile_funds_damage_and_life_gain_only_on_acceptance() {
    let _rules =
        fixture_rules::activate(&[(Card::Shock, &MILL), (Card::Duress, &MAY_EXILE_IF_MILLED)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::Duress, Zone::Library);
    let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(source).zone, Zone::Graveyard);
    assert_eq!(decline.state.players[player.index()].life, 20);
    assert_eq!(decline.state.players[opponent.index()].life, 20);

    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.state.players[opponent.index()].life, 17);
}
