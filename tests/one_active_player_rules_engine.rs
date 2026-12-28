use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const CONDUIT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLandFromGraveyard],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        cycling: false,
        exhaust: false,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Permanent,
        })),
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::OtherSpellsCastThisTurn,
                minimum: 1,
                skip: 1,
            },
            Instruction::Skip(3),
            Instruction::CastTargetedGraveyardPaid {
                spend_any_mana: false,
                exile_on_graveyard: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::OtherSpellsCastThisTurn,
                minimum: 1,
                skip: 1,
            },
            Instruction::ProhibitControllerCastingThisTurn,
        ],
    }],
    ..CardRules::EMPTY
};

const BASIC_LANDS: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 2,
    exclude: 0,
    subtype: None,
    basic: true,
    other: false,
    cards_only: false,
});

const UPKEEP_DAMAGE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::ActivePlayerStat(BASIC_LANDS),
                minimum: 2,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::damage_players(PlayerSet::Active, 2),
        ],
    }],
    ..CardRules::EMPTY
};

fn activate_target(game: &mut Game, source: CardId, target: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn paid_graveyard_cast_only_prohibits_further_spells_for_the_player_who_cast() {
    let source_def = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(source_def, &CONDUIT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, source_def, Zone::Battlefield);
        let own_shock = put(&mut game, player, "Shock", Zone::Hand);
        let opposing_shock = put(&mut game, player.other(), "Shock", Zone::Hand);
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        let creature = put(&mut game, player, "Hill Giant", Zone::Graveyard);
        let before = game.snapshot();

        activate_target(&mut game, source, creature);
        let action = Action::CastExiledDuringResolution {
            object: game.object_ref(creature),
            face: CastFace::Normal,
        };
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|row| *row == action)
            .unwrap();
        let mut branch = game.clone();
        branch.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), branch.snapshot());
        assert!(!game.observe(player).casting_prohibited);
        pay(&mut game);
        if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
            assert_eq!(
                game.legal_actions(),
                [Action::Concede, Action::FinishResolutionCasts]
            );
            act(&mut game, Action::FinishResolutionCasts);
        }
        assert!(game.observe(player).casting_prohibited);
        assert!(!game.observe(player.other()).casting_prohibited);
        assert!(
            !game
                .legal_actions()
                .contains(&Action::AnnounceCast { card: own_shock })
        );
        if game.actor() == Some(player) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, opposing_shock, Some(Target::Player(player)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
        assert!(
            game.legal_actions()
                .contains(&Action::PlayLand { card: land })
        );

        branch.restore(&saved).unwrap();
        act(&mut branch, Action::FinishResolutionCasts);
        assert_eq!(branch.object_view(creature).zone, Zone::Graveyard);
        assert!(!branch.observe(player).casting_prohibited);

        branch.restore(&before).unwrap();
        cast(&mut branch, own_shock, Some(Target::Player(player.other())));
        settle(&mut branch);
        activate_target(&mut branch, source, creature);
        assert_eq!(branch.state.pending, Pending::Priority);
        assert_eq!(branch.object_view(creature).zone, Zone::Graveyard);
        assert!(!branch.observe(player).casting_prohibited);

        game.finish_cleanup();
        assert!(!game.observe(player).casting_prohibited);
    }
}

#[test]
fn upkeep_player_basic_lands_are_counted_at_resolution() {
    let source = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(source, &UPKEEP_DAMAGE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player.other(), source, Zone::Battlefield);
        let counted = put(&mut game, player, "Mountain", Zone::Battlefield);
        let second = put(&mut game, player, "Forest", Zone::Battlefield);
        put(&mut game, player, "Sacred Foundry", Zone::Battlefield);
        for _ in 0..2 {
            put(&mut game, player.other(), "Forest", Zone::Battlefield);
        }
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        let life = |game: &Game, seat: Player| game.observe(player).players[seat.index()].life;
        let start = life(&game, player);
        let start_other = life(&game, player.other());
        let mut protected = game.clone();
        settle(&mut protected);
        assert_eq!(life(&protected, player), start);

        game.move_object(second, Zone::Exile);
        assert_eq!(game.object_view(counted).zone, Zone::Battlefield);
        settle(&mut game);
        assert_eq!(life(&game, player), start - 2);
        assert_eq!(life(&game, player.other()), start_other);
    }
}

#[test]
fn named_counter_count_covers_every_controlled_permanent_once() {
    let mut game = scenario(Player::P0);
    let controller = Player::P0;
    let creature = put(&mut game, controller, "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut game, controller, "Candy Trail", Zone::Battlefield);
    let land = put(&mut game, controller, "Forest", Zone::Battlefield);
    let off_kind = put(&mut game, controller, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut game, controller.other(), "Forest", Zone::Battlefield);
    for object in [creature, artifact, land, opposing] {
        game.add_counter(object, CounterKind::Oil, 2);
    }
    game.add_counter(off_kind, CounterKind::PlusOne, 1);
    let stat = StatValue::ControlledPermanentsWithCounter(CounterKind::Oil);
    let count = |game: &Game| game.stat_value(stat, game.object_ref(creature), controller);
    assert_eq!(count(&game), 3);
    let saved = game.snapshot();
    game.record_control(game.object_ref(artifact), controller.other(), None);
    assert_eq!(count(&game), 2);
    game.move_object(land, Zone::Graveyard);
    assert_eq!(count(&game), 1);
    game.restore(&saved).unwrap();
    assert_eq!(count(&game), 3);
}
