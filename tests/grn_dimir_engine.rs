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
            Instruction::May { skip: 1 },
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

    let mut blocked = game.clone();
    put(
        &mut blocked,
        player.other(),
        "Grafdigger's Cage",
        Zone::Battlefield,
    );
    settle(&mut blocked);
    assert_eq!(blocked.object_view(source).zone, Zone::Graveyard);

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
    let chill = Card::from_name("Duress").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &MILL), (chill, &MAY_EXILE_IF_MILLED)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, chill, Zone::Library);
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

const SCRY: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::Scry(1)]),
    ..CardRules::EMPTY
};
const SURVEIL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::Surveil(1)]),
    ..CardRules::EMPTY
};
const FIRST_SURVEIL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FirstSurveilThisTurn,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(PlayerSet::Opponent, 1)],
    }],
    ..CardRules::EMPTY
};
const GRAVEYARD_SURVEIL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::SourceInYourGraveyard,
                event: &TriggerCondition::Surveilled,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayControllerLifeScaled {
                amount: AmountValue::Fixed(3),
                skip: 1,
            },
            Instruction::ReturnSourceToHand(TargetZone::Graveyard),
        ],
    }],
    ..CardRules::EMPTY
};
const SURVEIL_DEATHTOUCH: KeywordGrant = KeywordGrant {
    condition: Some(StatValue::SurveilledThisTurn),
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    source_only: true,
    own_turn: false,
    keywords: Keywords::DEATHTOUCH,
};
const SURVEIL_COMBAT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::Expression {
                value: StatValue::SurveilledThisTurn,
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::SourceCombatDamageToPlayer,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(0, SURVEIL_DEATHTOUCH)],
    }],
    extras: &CardExtras {
        keyword_grants: &[SURVEIL_DEATHTOUCH],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn arrange(game: &mut Game, card: CardId, destination: LibraryDestination) {
    act(game, Action::ArrangeLibrary { card, destination });
}

#[test]
fn first_surveil_is_global_for_this_player_and_ignores_scry_and_reentry() {
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &SCRY),
        (Card::from_name("Opt").unwrap(), &SURVEIL),
        (Card::GrizzlyBears, &FIRST_SURVEIL),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let top = put(&mut game, player, "Mountain", Zone::Library);
    let scry = spawn(&mut game, player, Card::Shock, Zone::Hand);
    let watcher = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Battlefield);
    cast(&mut game, scry, None);
    pass_pair(&mut game);
    arrange(&mut game, top, LibraryDestination::Top);
    let after_scry = game.observe(opponent);
    assert!(after_scry.players[player.index()].scried_or_surveilled_this_turn);
    assert!(!after_scry.players[player.index()].surveilled_this_turn);

    let first = spawn(
        &mut game,
        player,
        Card::from_name("Opt").unwrap(),
        Zone::Hand,
    );
    cast(&mut game, first, None);
    pass_pair(&mut game);
    arrange(&mut game, top, LibraryDestination::Top);
    settle(&mut game);
    assert!(game.observe(opponent).players[player.index()].surveilled_this_turn);
    assert!(!game.observe(opponent).players[opponent.index()].surveilled_this_turn);
    assert_eq!(game.state.players[player.index()].life, 20);

    game.change_controller(game.object_ref(watcher), player);
    game.move_object(watcher, Zone::Exile);
    game.move_object(watcher, Zone::Battlefield);
    game.change_controller(game.object_ref(watcher), player);
    let second = spawn(
        &mut game,
        player,
        Card::from_name("Opt").unwrap(),
        Zone::Hand,
    );
    cast(&mut game, second, None);
    pass_pair(&mut game);
    arrange(&mut game, top, LibraryDestination::Top);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 20);

    game.begin_turn();
    assert!(!game.observe(opponent).players[player.index()].surveilled_this_turn);
    game.state.pending = Pending::Priority;
    game.state.step = Step::Main1;
    game.state.active = player;
    game.state.priority = player;
    while let Some(library_card) = game.top_library_card(player) {
        game.move_object(library_card, Zone::Exile);
    }
    let empty_look = spawn(
        &mut game,
        player,
        Card::from_name("Opt").unwrap(),
        Zone::Hand,
    );
    game.state.players[player.index()].mana = [8; 6];
    cast(&mut game, empty_look, None);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 19);
    assert!(game.observe(opponent).players[player.index()].surveilled_this_turn);
}

#[test]
fn surveil_from_graveyard_observes_its_own_arrival_and_checks_its_incarnation() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &SURVEIL),
        (Card::GrizzlyBears, &GRAVEYARD_SURVEIL),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let watcher = spawn(&mut game, player, Card::GrizzlyBears, Zone::Library);
    let spell = spawn(
        &mut game,
        player,
        Card::from_name("Opt").unwrap(),
        Zone::Hand,
    );
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    arrange(&mut game, watcher, LibraryDestination::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(
        game.state.stack[0].source().unwrap().object,
        game.object_ref(watcher)
    );

    let mut stale = game.clone();
    stale.move_object(watcher, Zone::Exile);
    stale.move_object(watcher, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.state.players[player.index()].life, 20);
    assert_eq!(stale.object_view(watcher).zone, Zone::Graveyard);

    let mut decline = game.clone();
    pass_pair(&mut decline);
    act(&mut decline, Action::DeclineResolutionLife);
    assert_eq!(decline.state.players[player.index()].life, 20);
    assert_eq!(decline.object_view(watcher).zone, Zone::Graveyard);
    let spell = spawn(
        &mut decline,
        player,
        Card::from_name("Opt").unwrap(),
        Zone::Hand,
    );
    let top = decline.top_library_card(player).unwrap();
    cast(&mut decline, spell, None);
    pass_pair(&mut decline);
    arrange(&mut decline, top, LibraryDestination::Top);
    pass_pair(&mut decline);
    act(&mut decline, Action::PayResolutionLife);
    assert_eq!(decline.state.players[player.index()].life, 17);
    assert_eq!(decline.object_view(watcher).zone, Zone::Hand);
}

#[test]
fn a_live_surveil_condition_tracks_control_and_only_player_combat_damage() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &SURVEIL),
        (Card::GrizzlyBears, &SURVEIL_COMBAT),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let unrelated = put(
        &mut game,
        opponent,
        "Liliana of the Veil",
        Zone::Battlefield,
    );
    let spell = spawn(
        &mut game,
        player,
        Card::from_name("Opt").unwrap(),
        Zone::Hand,
    );
    assert!(
        !game
            .object_view(source)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    let top = game.top_library_card(player).unwrap();
    arrange(&mut game, top, LibraryDestination::Top);
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
    let damage = DamageEvent {
        preventable: true,
        source: game.damage_source(source),
        target: Target::Player(opponent),
        amount: 1,
        combat: true,
    };
    let mut stolen = game.clone();
    stolen.change_controller(stolen.object_ref(source), opponent);
    assert!(
        !stolen
            .object_view(source)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
    for event in [
        DamageEvent {
            combat: false,
            ..damage
        },
        DamageEvent {
            target: Target::Card(unrelated),
            ..damage
        },
    ] {
        let mut other = game.clone();
        other.apply_damage_batch(&[event]);
        other.advance_replacements(false);
        assert!(other.state.stack.is_empty() && other.state.pending_triggers.is_empty());
    }

    game.apply_damage_batch(&[damage]);
    game.advance_replacements(false);
    game.change_controller(game.object_ref(source), opponent);
    assert!(
        !game
            .object_view(source)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.object_view(top).owner, player);
}

const SURVEIL_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OptionalAdditionalSurveilCards(2)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn optional_surveillance_stacks_before_one_private_look() {
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &SCRY),
        (Card::from_name("Opt").unwrap(), &SURVEIL),
        (Card::GrizzlyBears, &SURVEIL_PROVIDER),
        (Card::HillGiant, &FIRST_SURVEIL),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let first = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let second = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Battlefield);
    let gone = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    game.move_object(gone, Zone::Exile);
    spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let scry = spawn(&mut game, player, Card::Shock, Zone::Hand);
    let spell = spawn(
        &mut game,
        player,
        Card::from_name("Opt").unwrap(),
        Zone::Hand,
    );
    let top = put(&mut game, player, "Mountain", Zone::Library);
    cast(&mut game, scry, None);
    pass_pair(&mut game);
    assert!(game.observe(player).surveil_increase.is_none());
    arrange(&mut game, top, LibraryDestination::Top);

    cast(&mut game, spell, None);
    pass_pair(&mut game);
    let before = game.observe(player);
    let offer = before.surveil_increase.unwrap();
    assert_eq!(offer.current_look, 1);
    assert_eq!(offer.additional_cards, 2);
    assert_eq!(offer.source, game.object_ref(first));
    assert!(before.library_choice.is_none());
    assert_eq!(game.observe(opponent).surveil_increase, Some(offer));
    assert!(game.observe(opponent).library_choice.is_none());
    assert!(!before.players[player.index()].surveilled_this_turn);
    let accept = Action::ChooseOptional { accept: true };
    assert_eq!(game.apply(opponent, accept.clone()), Err(Error::WrongActor));

    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(
        declined
            .observe(player)
            .library_choice
            .unwrap()
            .remaining
            .len(),
        1
    );

    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == accept)
        .unwrap();
    let revision = game.revision();
    let mut indexed = game.clone();
    act(&mut game, accept.clone());
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    let next = game.observe(player);
    assert_eq!(
        next.surveil_increase.unwrap().source,
        game.object_ref(second)
    );
    assert_eq!(next.surveil_increase.unwrap().current_look, 3);
    assert!(next.library_choice.is_none());
    act(&mut game, accept);
    let looked = game.observe(player).library_choice.unwrap();
    assert_eq!(looked.remaining.len(), 5);
    assert_eq!(looked.remaining[0].id, top);
    assert!(game.observe(opponent).library_choice.is_none());
    let mut cards = looked.remaining.iter();
    let first = cards.next().unwrap().id;
    arrange(&mut game, first, LibraryDestination::Graveyard);
    assert_eq!(game.object_view(first).zone, Zone::Library);
    for card in cards {
        arrange(&mut game, card.id, LibraryDestination::Top);
    }
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 19);
}

const SELECT_GRAVEYARD_CAST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Surveil(1),
            Instruction::ChooseInstantSorceryGraveyardCastThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_graveyard_cast_selection_can_choose_its_own_surveilled_spell() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SELECT_GRAVEYARD_CAST)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let selected = put(&mut game, player, "Shock", Zone::Library);
    let foreign = put(&mut game, opponent, "Shock", Zone::Graveyard);
    let creature = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let other = put(&mut game, player, "Divination", Zone::Graveyard);
    let selection = spawn(
        &mut game,
        player,
        Card::from_name("Opt").unwrap(),
        Zone::Hand,
    );
    cast(&mut game, selection, None);
    pass_pair(&mut game);
    arrange(&mut game, selected, LibraryDestination::Graveyard);
    let choose = |game: &Game, card| Action::ChooseEffectObject {
        object: game.object_ref(card),
    };
    for object in [foreign, creature, selection] {
        let action = choose(&game, object);
        reject(&mut game, action);
    }
    assert!(game.legal_actions().contains(&choose(&game, other)));
    let pick = choose(&game, selected);
    act(&mut game, pick);
    let view = game.observe(player);
    let [permission] = view.paid_graveyard_cast_permissions.as_slice() else {
        panic!("expected one exact permission");
    };
    assert_eq!(permission.exact_card, Some(game.object_ref(selected)));
    let paid = |game: &Game, card| Action::AnnounceGraveyardPaid {
        object: game.object_ref(card),
        permission: permission.id,
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    };
    let wrong = paid(&game, other);
    reject(&mut game, wrong);
    let mut stale = game.clone();
    stale.move_object(selected, Zone::Exile);
    stale.move_object(selected, Zone::Graveyard);
    let wrong = paid(&stale, selected);
    reject(&mut stale, wrong);

    let announce = paid(&game, selected);
    act(&mut game, announce);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(selected).zone, Zone::Exile);
    assert_eq!(game.state.players[opponent.index()].life, 18);
}

const BORROW_OPPOSING_GRAVEYARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileGraveyardRememberCards(PlayerSet::Opponent),
            Instruction::ScheduleStepWithExiledResult {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 0,
            },
            Instruction::GrantExiledResultFlexibleCast,
            Instruction::ExileResolvingSpell,
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedStepIfAnyExiledCards,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnDelayedExiledCardsToGraveyards],
    }],
    ..CardRules::EMPTY
};

fn begin_end_step(game: &mut Game) {
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
}

#[test]
fn graveyard_exile_casts_with_any_type_and_returns_only_its_retained_cohort() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &BORROW_OPPOSING_GRAVEYARD)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let stolen = put(&mut game, opponent, "Shock", Zone::Graveyard);
    let land = put(&mut game, opponent, "Island", Zone::Graveyard);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Graveyard);
    let own = put(&mut game, player, "Island", Zone::Graveyard);
    let unrelated = put(&mut game, opponent, "Forest", Zone::Exile);
    let spell = spawn(
        &mut game,
        player,
        Card::from_name("Opt").unwrap(),
        Zone::Hand,
    );
    cast(&mut game, spell, None);
    settle(&mut game);
    for object in [stolen, land, creature, spell] {
        assert_eq!(game.object_view(object).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    reject(&mut game, Action::PlayLand { card: land });

    let mut empty = game.clone();
    for object in [stolen, land, creature] {
        empty.move_object(object, Zone::Hand);
        empty.move_object(object, Zone::Exile);
    }
    begin_end_step(&mut empty);
    assert!(empty.state.stack.is_empty());

    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceExile { card: stolen });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 18);
    assert_eq!(game.object_view(stolen).zone, Zone::Graveyard);
    game.move_object(stolen, Zone::Exile);
    begin_end_step(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    for object in [land, creature] {
        assert_eq!(game.object_view(object).zone, Zone::Graveyard);
        assert_eq!(game.object_view(object).owner, opponent);
    }
    for object in [stolen, unrelated, spell] {
        assert_eq!(game.object_view(object).zone, Zone::Exile);
    }
}

const STEAL_DAMAGE_LIBRARY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectPlayerLibraryFaceDownCast {
            player: PlayerSet::DamagedPlayer,
            look: 3,
        }],
    }],
    ..CardRules::EMPTY
};

fn combat_hit_for_library(game: &mut Game, source: CardId, opponent: Player) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(source),
        target: Target::Player(opponent),
        amount: 2,
        preventable: true,
        combat: true,
    }]);
    game.state_based_actions();
    game.prepare_triggers();
    pass_pair(game);
}

#[test]
fn damaged_players_library_is_private_and_only_the_exact_exile_may_be_cast() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &STEAL_DAMAGE_LIBRARY)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let land = put(&mut game, opponent, "Island", Zone::Library);
    let spell = put(&mut game, opponent, "Shock", Zone::Library);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Library);
    combat_hit_for_library(&mut game, source, opponent);
    let looked = game.observe(player).library_selection.unwrap();
    assert_eq!(looked.remaining.len(), 3);
    assert!(game.observe(opponent).library_selection.is_none());
    reject(&mut game, Action::FinishLibrarySelection);

    let mut picked_land = game.clone();
    act(&mut picked_land, Action::SelectLibrary { card: land });
    act(&mut picked_land, Action::FinishLibrarySelection);
    assert_eq!(picked_land.object_view(land).zone, Zone::Exile);
    assert_eq!(picked_land.object_view(spell).zone, Zone::Graveyard);
    reject(&mut picked_land, Action::PlayLand { card: land });
    assert!(
        picked_land
            .observe(opponent)
            .objects
            .iter()
            .all(|object| object.id != land)
    );

    act(&mut game, Action::SelectLibrary { card: spell });
    assert_eq!(game.object_view(creature).zone, Zone::Library);
    act(&mut game, Action::FinishLibrarySelection);
    for card in [land, creature] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    let exiled = game.object_ref(spell);
    assert!(game.exiled_face_down(exiled));
    assert!(
        game.observe(player)
            .objects
            .iter()
            .any(|object| object.reference == exiled)
    );
    assert!(
        game.observe(opponent)
            .objects
            .iter()
            .all(|object| object.reference != exiled)
    );
    game.move_object(source, Zone::Graveyard);

    let mut stale = game.clone();
    stale.move_object(spell, Zone::Hand);
    stale.move_object(spell, Zone::Exile);
    reject(&mut stale, Action::AnnounceExile { card: spell });
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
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
    assert_eq!(game.state.players[opponent.index()].life, 16);
}

#[test]
fn combat_library_choice_handles_short_and_empty_damaged_libraries() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &STEAL_DAMAGE_LIBRARY)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    while let Some(card) = game.top_library_card(opponent) {
        game.move_object(card, Zone::Hand);
    }
    let mut empty = game.clone();
    combat_hit_for_library(&mut empty, source, opponent);
    assert!(empty.observe(player).library_selection.is_none());
    assert!(empty.observe(player).exile_permissions.is_empty());

    let only = put(&mut game, opponent, "Shock", Zone::Library);
    combat_hit_for_library(&mut game, source, opponent);
    assert!(game.observe(player).library_selection.is_none());
    assert!(game.exiled_face_down(game.object_ref(only)));
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceExile { card: only })
    );
}

const RETAIN_NAMED_LEGENDARY_COPY: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueExactly {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            amount: AmountValue::ChosenX,
            value: None,
        })),
        program: &[
            Instruction::ActivationX,
            Instruction::CopySourceFromGraveyardKeepingNameLegendaryAndActivation {
                blueprint_group: 0,
            },
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const COPY_CREATURE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};

fn choose_copy_blueprint(game: &mut Game, value: u32, blueprint: CardId) {
    act(game, Action::ChooseX { value });
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(blueprint),
        },
    );
    pay(game);
    settle(game);
}

#[test]
fn a_named_legendary_copy_persists_and_passes_its_activation_to_other_copies() {
    let definition = Card::from_name("Dreadwing Scavenger").unwrap();
    let _rules = fixture_rules::activate(&[
        (definition, &RETAIN_NAMED_LEGENDARY_COPY),
        (Card::Shock, &COPY_CREATURE),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Battlefield);
    let elf = put(&mut game, player, "Llanowar Elves", Zone::Graveyard);
    let bear = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let giant = put(&mut game, opponent, "Hill Giant", Zone::Graveyard);
    let copy = spawn(&mut game, opponent, Card::Shock, Zone::Hand);
    let source_ref = game.object_ref(source);
    let activate = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(&mut game, activate.clone());
    choose_copy_blueprint(&mut game, 1, elf);
    assert_eq!(game.object_ref(source), source_ref);
    assert_eq!(game.object_view(source).name(), definition.name());
    assert!(game.object_view(source).is_legendary());
    assert_eq!(stats(&game, source), (1, 1));
    game.state.step = Step::End;
    game.give_priority();
    let mut after_cleanup = game.clone();
    pass_pair(&mut after_cleanup);
    assert_eq!(stats(&after_cleanup, source), (1, 1));
    assert!(after_cleanup.object_view(source).is_legendary());

    act(&mut game, Action::Pass);
    let token = game.state.objects.len() as CardId;
    cast(&mut game, copy, Some(Target::Card(source)));
    settle(&mut game);
    assert!(game.object_view(token).is_token());
    assert_eq!(game.object_view(token).name(), definition.name());
    assert!(game.object_view(token).is_legendary());
    let token_ref = game.object_ref(token);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::AnnounceRetainedCopyAbility { source: token_ref },
    );
    choose_copy_blueprint(&mut game, 4, giant);
    assert_eq!(stats(&game, token), (3, 3));
    assert_eq!(game.object_view(token).name(), definition.name());

    act(
        &mut game,
        Action::AnnounceRetainedCopyAbility { source: source_ref },
    );
    choose_copy_blueprint(&mut game, 2, bear);
    assert_eq!(stats(&game, source), (2, 2));
    assert_eq!(game.object_ref(source), source_ref);
    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    assert_eq!(stats(&game, source), (1, 3));
    assert!(!game.object_view(source).is_legendary());
    assert!(game.legal_actions().contains(&activate));
}

const PROHIBIT_GRAVEYARD_EXILE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeExiled],
    }],
    ..CardRules::EMPTY
};

#[test]
fn optional_exile_skips_a_prohibited_payment_but_honors_a_replaced_payment() {
    const CREATURE_WITH_EXILE_PAYMENT: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        ..MAY_EXILE_IF_MILLED
    };
    let creature = Card::GrizzlyBears;
    let prohibitor = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &MILL),
        (creature, &CREATURE_WITH_EXILE_PAYMENT),
        (prohibitor, &PROHIBIT_GRAVEYARD_EXILE),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, creature, Zone::Library);
    let mill = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, mill, None);
    pass_pair(&mut game);

    let mut prohibited = game.clone();
    spawn(&mut prohibited, opponent, prohibitor, Zone::Battlefield);
    pass_pair(&mut prohibited);
    reject(&mut prohibited, Action::ChooseOptional { accept: true });
    assert_eq!(prohibited.object_view(source).zone, Zone::Graveyard);
    assert_eq!(prohibited.state.players[player.index()].life, 20);
    assert_eq!(prohibited.state.players[opponent.index()].life, 20);

    pass_pair(&mut game);
    struct ResetRedirect;
    impl Drop for ResetRedirect {
        fn drop(&mut self) {
            zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|row| row.set(None));
        }
    }
    let _reset = ResetRedirect;
    zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD
        .with(|row| row.set(Some(game.object_ref(source))));
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.state.players[opponent.index()].life, 17);
}

const STACK_MANA_COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const STACK_MANA_CEILING: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueAtMost {
            base: &TargetRule::SpellKinds {
                kinds: 4 | 8,
                excluded: 0,
            },
            amount: AmountValue::Fixed(4),
            maximum: None,
        })),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
const STACK_MANA_EXACT_X: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            mana_component: true,
            colored: [0, 0, 0, 1, 0, 0],
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueExactly {
            base: &TargetRule::YourSpellKinds { kinds: 4 | 8 },
            amount: AmountValue::ChosenX,
            value: None,
        })),
        program: &[
            Instruction::ActivationX,
            Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions::NONE,
            },
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn stack_mana_value_targets_read_the_exact_physical_face_and_virtual_copy() {
    let opt = Card::from_name("Opt").unwrap();
    let cancel = Card::from_name("Cancel").unwrap();
    let _rules = fixture_rules::activate(&[
        (opt, &STACK_MANA_COPY),
        (cancel, &STACK_MANA_CEILING),
        (Card::GrizzlyBears, &STACK_MANA_EXACT_X),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let mage = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let variable = put(&mut game, player, "Silver Scrutiny", Zone::Hand);
    let copy = spawn(&mut game, player, opt, Zone::Hand);
    let counter = spawn(&mut game, player, cancel, Zone::Hand);
    let cheap = put(&mut game, player, "Shock", Zone::Hand);
    let split = put(&mut game, player, "Consecrate // Consume", Zone::Hand);
    let grave = put(&mut game, opponent, "Forest", Zone::Graveyard);

    act(&mut game, Action::AnnounceCast { card: variable });
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    cast(&mut game, copy, Some(Target::Spell(variable)));
    pass_pair(&mut game);
    let packet = game.state.stack.last().unwrap();
    assert!(packet.is_copy);
    assert_eq!(packet.mana_value(), 5);
    let virtual_spell = Target::Stack(packet.id);
    cast(&mut game, cheap, Some(Target::Player(opponent)));

    let mut cap = game.clone();
    act(
        &mut cap,
        Action::AnnounceSplit {
            card: split,
            half: SplitHalf::Left,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    if matches!(cap.state.pending, Pending::SpellCost { .. }) {
        choose(&mut cap, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
    act(
        &mut cap,
        Action::ChooseTarget {
            target: Target::Card(grave),
        },
    );
    pay(&mut cap);
    assert_eq!(cap.state.stack.last().unwrap().mana_value(), 2);
    assert_eq!(
        Card::from_name("Consecrate // Consume")
            .unwrap()
            .fixed_mana_value(),
        6
    );
    act(&mut cap, Action::AnnounceCast { card: counter });
    for target in [Target::Spell(variable), virtual_spell] {
        reject(&mut cap, Action::ChooseTarget { target });
    }
    assert!(cap.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Spell(cheap)
    }));
    act(
        &mut cap,
        Action::ChooseTarget {
            target: Target::Spell(split),
        },
    );
    pay(&mut cap);
    pass_pair(&mut cap);
    assert_eq!(cap.object_view(split).zone, Zone::Graveyard);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: mage,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    assert_eq!(
        game.x_choice().unwrap().intervals,
        [
            XInterval {
                minimum: 1,
                maximum: 1
            },
            XInterval {
                minimum: 5,
                maximum: 5
            },
        ]
    );
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 5 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(cheap),
        },
    );
    assert!(game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Spell(variable)
    }));
    let choose_copy = Action::ChooseTarget {
        target: virtual_spell,
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choose_copy)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, choose_copy);
    assert_eq!(indexed.snapshot(), game.snapshot());
    pay(&mut game);
    pass_pair(&mut game);
    let new_copy = game.state.stack.last().unwrap();
    assert!(new_copy.is_copy);
    assert_eq!(new_copy.x, Some(3));
    assert_eq!(new_copy.mana_value(), 5);
}

#[test]
fn scalar_activation_keeps_every_funded_sparse_stack_mana_value() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &STACK_MANA_EXACT_X)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let mage = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 140];

    // Assemble distinct live spell packets to isolate the declaration domain.
    // The announcement, target and payment all use the normal action path.
    let mut middle = None;
    for value in (2..=140).step_by(2) {
        let card = put(&mut game, player, "Silver Scrutiny", Zone::Hand);
        let mut spell = game.cast_item(player, card, [0; 6]);
        spell.x = Some(value - 2);
        game.state.stack.push(spell);
        if value == 70 {
            middle = Some(card);
        }
    }
    for (controller, value) in [(player.other(), 3), (player, 142)] {
        let card = put(&mut game, controller, "Silver Scrutiny", Zone::Hand);
        let mut spell = game.cast_item(controller, card, [0; 6]);
        spell.x = Some(value - 2);
        game.state.stack.push(spell);
    }

    act(
        &mut game,
        Action::AnnounceActivate {
            card: mage,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let middle_x = Action::ChooseX { value: 70 };
    let mut raw = game.clone();
    act(&mut raw, middle_x.clone());
    Game::take_target_walks();
    let domain = game.x_choice().unwrap();
    assert_eq!(Game::take_target_walks(), 1);
    assert_eq!(domain.intervals.len(), 70);
    for value in 0..=143 {
        assert_eq!(
            domain.contains(value),
            (2..=140).contains(&value) && value % 2 == 0
        );
    }
    reject(&mut game, Action::ChooseX { value: 3 });
    reject(&mut game, Action::ChooseX { value: 142 });
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == middle_x)
        .unwrap();
    let revision = game.revision();
    game.apply_index(player, revision, index).unwrap();
    assert_eq!(game.snapshot(), raw.snapshot());

    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(middle.unwrap()),
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.mana_value(), 70);
}

const COPY_AS_ARTIFACT_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions {
                artifact: true,
                ..CopyExceptions::NONE
            },
        }],
    ),
    ..CardRules::EMPTY
};
const NONARTIFACT_CREATURE_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::SpellKinds {
            kinds: 1,
            excluded: 16,
        })),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
const OPPOSING_ARTIFACT_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::SpellKindsControlled {
            kinds: 16,
            excluded: 0,
            relation: 1,
        })),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
const OWN_ARTIFACT_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::YourSpellKinds { kinds: 16 })),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};

#[test]
fn stack_type_rules_follow_copy_exceptions_and_live_controller() {
    let opt = Card::from_name("Opt").unwrap();
    let cancel = Card::from_name("Cancel").unwrap();
    let negate = Card::from_name("Negate").unwrap();
    let murder = Card::from_name("Murder").unwrap();
    let _rules = fixture_rules::activate(&[
        (opt, &STACK_MANA_COPY),
        (Card::Shock, &COPY_AS_ARTIFACT_SPELL),
        (cancel, &NONARTIFACT_CREATURE_SPELL),
        (negate, &OPPOSING_ARTIFACT_SPELL),
        (murder, &OWN_ARTIFACT_SPELL),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    put(
        &mut game,
        opponent,
        "Encroaching Mycosynth",
        Zone::Battlefield,
    );
    let original = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Hand);
    let copy = spawn(&mut game, player, opt, Zone::Hand);
    let copy_as_artifact = spawn(&mut game, player, Card::Shock, Zone::Hand);
    let nonartifact = spawn(&mut game, player, cancel, Zone::Hand);
    let opposing_artifact = spawn(&mut game, player, negate, Zone::Hand);
    let own_artifact = spawn(&mut game, player, murder, Zone::Hand);

    cast(&mut game, original, None);
    let original = Target::Spell(original);
    act(&mut game, Action::Pass);
    cast(&mut game, copy, Some(original));
    pass_pair(&mut game);
    let plain_copy = Target::Stack(game.state.stack.last().unwrap().id);
    act(&mut game, Action::Pass);
    cast(&mut game, copy_as_artifact, Some(original));
    pass_pair(&mut game);
    let artifact_copy = Target::Stack(game.state.stack.last().unwrap().id);
    act(&mut game, Action::Pass);

    for (counter, allowed, rejected) in [
        (nonartifact, plain_copy, [original, artifact_copy]),
        (opposing_artifact, original, [plain_copy, artifact_copy]),
        (own_artifact, artifact_copy, [original, plain_copy]),
    ] {
        let mut branch = game.clone();
        act(&mut branch, Action::AnnounceCast { card: counter });
        for target in rejected {
            reject(&mut branch, Action::ChooseTarget { target });
        }
        act(&mut branch, Action::ChooseTarget { target: allowed });
        pay(&mut branch);
        pass_pair(&mut branch);
        assert_eq!(branch.state.stack.len(), 2);
    }
}
