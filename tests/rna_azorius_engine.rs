//! Shared resolution and turn rules needed by the Azorius set scenarios.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const MAIN_PHASE_AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastDuringOwnMainPhase,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Attached,
            keywords: Keywords::LIFELINK,
        }],
    }],
    ..CardRules::EMPTY
};
const INSTANT_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CasterMainPhase {
                filter: &CastFilter::Instant,
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
const COPY_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn addendum_aura_uses_exact_cast_history_at_entry_and_trigger_resolution() {
    let aura_card = named("Stasis Field");
    let _rules = fixture_rules::activate(&[(aura_card, &MAIN_PHASE_AURA)]);
    for player in [Player::P0, Player::P1] {
        for (active, cast_step, entry_step, qualifies) in [
            (player, Step::Main1, Step::End, true),
            (player, Step::Main2, Step::End, true),
            (player, Step::Upkeep, Step::Main1, false),
            (player.other(), Step::Main1, Step::Main2, false),
        ] {
            let mut game = scenario(active);
            let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
            let aura = spawn(&mut game, player, aura_card, Zone::Hand);
            game.state.step = cast_step;
            if active == player {
                let shock = put(&mut game, player, "Shock", Zone::Hand);
                cast(&mut game, shock, Some(Target::Player(player.other())));
            } else {
                act(&mut game, Action::Pass);
            }
            cast(&mut game, aura, Some(Target::Card(creature)));
            game.state.step = entry_step;
            pass_pair(&mut game);
            assert_eq!(game.object_view(aura).zone, Zone::Battlefield);
            assert_eq!(
                game.state
                    .stack
                    .iter()
                    .any(|row| matches!(row.kind, StackKind::TriggeredAbility { .. })),
                qualifies
            );
            settle(&mut game);
            assert_eq!(
                game.keywords(creature).contains(Keywords::LIFELINK),
                qualifies
            );

            game.move_object(aura, Zone::Exile);
            game.state.step = Step::Main1;
            let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
            let mut entry = game.entry_move(aura, Zone::Battlefield, false);
            entry.attachment = Some(game.object_ref(second));
            game.stage_entries(vec![entry], None);
            game.advance_entries();
            game.prepare_triggers();
            assert!(game.state.stack.is_empty());
            assert!(!game.keywords(second).contains(Keywords::LIFELINK));
        }
    }
}

#[test]
fn addendum_aura_copy_enters_without_inheriting_the_original_cast() {
    let aura_card = named("Stasis Field");
    let copier_card = named("Giant Growth");
    let _rules =
        fixture_rules::activate(&[(aura_card, &MAIN_PHASE_AURA), (copier_card, &COPY_SPELL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let aura = spawn(&mut game, player, aura_card, Zone::Hand);
    let copier = spawn(&mut game, player, copier_card, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    cast(&mut game, copier, Some(Target::Spell(aura)));
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let copy = copy.source.unwrap().id;
    pass_pair(&mut game);
    assert_eq!(game.object_view(copy).zone, Zone::Battlefield);
    assert_eq!(game.state.stack.len(), 1);
    assert!(!game.keywords(creature).contains(Keywords::LIFELINK));
    settle(&mut game);
    assert!(game.keywords(creature).contains(Keywords::LIFELINK));
}

#[test]
fn main_phase_cast_observer_matches_its_controllers_instants_with_a_nonempty_stack() {
    let provider = named("Phyrexian Arena");
    let _rules = fixture_rules::activate(&[(provider, &INSTANT_OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player, provider, Zone::Battlefield);
        let sorcery = put(&mut game, player, "Divination", Zone::Hand);
        let shock = put(&mut game, player, "Shock", Zone::Hand);
        let opposing = put(&mut game, player.other(), "Shock", Zone::Hand);
        cast(&mut game, sorcery, None);
        assert_eq!(game.state.stack.len(), 1);
        let mut off_phase = game.clone();
        off_phase.state.step = Step::Upkeep;
        cast(&mut off_phase, shock, Some(Target::Player(player.other())));
        settle(&mut off_phase);
        assert_eq!(off_phase.state.players[player.index()].life, 20);

        act(&mut game, Action::Pass);
        cast(&mut game, opposing, Some(Target::Player(player)));
        assert_eq!(game.state.stack.len(), 2);
        act(&mut game, Action::Pass);
        cast(&mut game, shock, Some(Target::Player(player.other())));
        assert_eq!(game.state.stack.len(), 4);
        game.state.step = Step::End;
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 19);
    }
}

#[test]
fn opening_reveals_are_public_and_schedule_separate_private_scries_for_each_seat() {
    const REVEALER: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::scry(3)],
        }],
        extras: &CardExtras {
            opening_hand_upkeep_trigger: Some(0),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let revealer = named("Air Elemental");
    let _rules = fixture_rules::activate(&[(revealer, &REVEALER)]);
    for starter in [Player::P0, Player::P1] {
        let mut game = Game::new(Config {
            decks: [vec![revealer; 12], vec![revealer; 12]],
            seed: 20261226,
            starting_player: starter,
            deck_rules: DeckRules::Freeform,
        })
        .unwrap();
        act(&mut game, Action::Keep);
        act(&mut game, Action::Keep);
        let mut reveals = game
            .legal_actions()
            .into_iter()
            .filter_map(|action| match action {
                Action::RevealOpeningHand { object } => Some(object),
                _ => None,
            });
        let first = reveals.next().unwrap();
        let second = reveals.next().unwrap();
        let declined = reveals.next().unwrap();
        assert!(game.observe(starter.other()).known_hand.is_empty());
        let choice = Action::RevealOpeningHand { object: first };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(starter, indexed.revision(), index)
            .unwrap();
        act(&mut game, choice.clone());
        assert!(game.snapshot() == indexed.snapshot());
        reject(&mut game, choice);
        let public = game.observe(starter.other());
        assert_eq!(public.known_hand, [first]);
        assert!(public.objects.iter().any(|card| card.reference == first));
        assert!(public.objects.iter().all(|card| card.reference != declined));
        assert_eq!(game.object_view(first.card).zone, Zone::Hand);
        act(&mut game, Action::RevealOpeningHand { object: second });
        assert!(game.state.stack.is_empty());
        act(&mut game, Action::FinishOpeningHand);
        let opponent = starter.other();
        assert_eq!(game.actor(), Some(opponent));
        let their_card = game
            .legal_actions()
            .into_iter()
            .find_map(|action| match action {
                Action::RevealOpeningHand { object } => Some(object),
                _ => None,
            })
            .unwrap();
        act(&mut game, Action::RevealOpeningHand { object: their_card });
        act(&mut game, Action::FinishOpeningHand);
        assert_eq!(game.state.step, Step::Upkeep);
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });

        let top = game.top_library_card(starter).unwrap();
        scry_and_keep(&mut game, starter, top);
        assert_eq!(game.state.stack.len(), 1);
        scry_and_keep(&mut game, starter, top);
        assert!(game.state.stack.is_empty());
        assert_eq!(game.observe(opponent).delayed_steps.unwrap().len(), 1);

        // The second seat's trigger survives its revealed source leaving hand.
        game.move_object(their_card.card, Zone::Graveyard);
        for _ in 0..40 {
            if game.state.active == opponent && game.state.step == Step::Upkeep {
                break;
            }
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::Pass
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                        | Action::Discard { .. }
                )
            });
        }
        assert_eq!(game.state.active, opponent);
        assert_eq!(game.state.step, Step::Upkeep);
        let top = game.top_library_card(opponent).unwrap();
        scry_and_keep(&mut game, opponent, top);
        assert!(game.observe(starter).delayed_steps.is_none());
    }
}

fn scry_and_keep(game: &mut Game, player: Player, top: CardId) {
    pass_pair(game);
    let choice = game.observe(player).library_choice.unwrap();
    assert_eq!(choice.remaining.len(), 3);
    assert!(choice.remaining.iter().any(|row| row.id == top));
    assert!(game.observe(player.other()).library_choice.is_none());
    let remaining: Vec<_> = choice
        .remaining
        .into_iter()
        .map(|row| row.id)
        .filter(|&id| id != top)
        .collect();
    // The first card assigned to the top is the next one seen there.
    for card in std::iter::once(top).chain(remaining) {
        act(
            game,
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Top,
            },
        );
    }
    assert_eq!(game.top_library_card(player), Some(top));
}

const TAP_AND_SKIP: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(-9),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        program: &[
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Targeted,
                    kinds: 0,
                },
                predicates: &[],
                effect: BattlefieldGroupEffect::Tap,
            },
            Instruction::SkipNextUntapStep(PlayerSet::Targeted),
        ],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
const UNTAP_DURING_OPPONENTS_STEP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::UntapDuringOtherUntapSteps],
    }],
    ..CardRules::EMPTY
};
const COPY_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ABILITY)),
        &[Instruction::COPY_TARGET_ABILITY],
    ),
    ..CardRules::EMPTY
};

fn announce_tap_and_skip(game: &mut Game, caster: Player, definition: Card) {
    let walker = spawn(game, caster, definition, Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 10);
    act(
        game,
        Action::AnnounceActivate {
            card: walker,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        game,
        Action::ChooseTarget {
            target: Target::Player(caster),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(caster.other()),
        },
    );
    pay(game);
}

fn approach_next_turn(game: &mut Game) {
    game.state.step = Step::End;
    game.give_priority();
    act(game, Action::Pass);
}

#[test]
fn a_skipped_untap_step_omits_phasing_and_untaps_and_keeps_exact_untap_locks() {
    let walker = named("The Wanderer");
    let foreign_untapper = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[
        (walker, &TAP_AND_SKIP),
        (foreign_untapper, &UNTAP_DURING_OPPONENTS_STEP),
    ]);
    for caster in [Player::P0, Player::P1] {
        let victim = caster.other();
        let mut game = scenario(caster);
        let forest = put(&mut game, victim, "Forest", Zone::Battlefield);
        let locked = put(&mut game, victim, "Bear Cub", Zone::Battlefield);
        let artifact = put(&mut game, victim, "Candy Trail", Zone::Battlefield);
        let phased = put(&mut game, victim, "Hill Giant", Zone::Battlefield);
        let own_land = put(&mut game, caster, "Forest", Zone::Battlefield);
        let untapper = spawn(&mut game, caster, foreign_untapper, Zone::Battlefield);
        game.state.objects[untapper as usize].tapped = true;
        game.phase_out_batch(&[phased]);
        game.become_day_night(DayNight::Day);
        announce_tap_and_skip(&mut game, caster, walker);
        settle(&mut game);
        for id in [forest, locked, artifact] {
            assert!(game.object_view(id).tapped);
        }
        assert!(!game.object_view(own_land).tapped);
        assert_eq!(
            game.observe(caster).players[victim.index()].untap_steps_to_skip,
            1
        );
        // A permanent that enters after the tap instruction still misses the whole step.
        let late = put(&mut game, victim, "Island", Zone::Battlefield);
        game.state.objects[late as usize].tapped = true;
        game.prevent_next_controller_untaps(vec![locked]);
        game.add_counter(artifact, CounterKind::Stun, 1);

        approach_next_turn(&mut game);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.active, victim);
        assert_eq!(game.state.step, Step::Upkeep);
        assert_eq!(
            game.observe(caster).players[victim.index()].untap_steps_to_skip,
            0
        );
        assert_eq!(game.observe(caster).day_night, Some(DayNight::Day));
        assert!(game.object_view(phased).phased_out);
        for id in [forest, locked, artifact, late, untapper] {
            assert!(game.object_view(id).tapped);
        }
        assert_eq!(
            game.observe(caster).next_controller_untap_locks,
            [game.object_ref(locked)]
        );
        assert_eq!(game.counter_count(artifact, CounterKind::Stun), 1);

        for _ in 0..2 {
            approach_next_turn(&mut game);
            act(&mut game, Action::Pass);
        }
        assert_eq!(game.state.active, victim);
        assert_eq!(game.state.step, Step::Upkeep);
        assert!(!game.object_view(phased).phased_out);
        assert!(game.object_view(locked).tapped);
        assert!(game.object_view(artifact).tapped);
        assert_eq!(game.counter_count(artifact, CounterKind::Stun), 0);
        assert!(!game.object_view(forest).tapped);
        assert!(!game.object_view(late).tapped);
        assert!(game.observe(caster).next_controller_untap_locks.is_empty());
    }
}

#[test]
fn copied_untap_skip_effects_consume_one_per_turn_and_survive_branch_and_restore() {
    let walker = named("The Wanderer");
    let copier = named("Giant Growth");
    let _rules = fixture_rules::activate(&[(walker, &TAP_AND_SKIP), (copier, &COPY_ABILITY)]);
    let caster = Player::P0;
    let victim = caster.other();
    let mut game = scenario(caster);
    let land = put(&mut game, victim, "Island", Zone::Battlefield);
    let copied = spawn(&mut game, caster, copier, Zone::Hand);
    announce_tap_and_skip(&mut game, caster, walker);
    let ability = game.state.stack.last().unwrap().id;
    cast(&mut game, copied, Some(Target::Stack(ability)));
    pass_pair(&mut game);
    assert!(matches!(game.state.pending, Pending::Retarget { .. }));
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(
        game.observe(victim).players[victim.index()].untap_steps_to_skip,
        2
    );

    approach_next_turn(&mut game);
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(victim, game.revision(), index).unwrap();
    act(&mut game, Action::Pass);
    assert!(indexed.snapshot() == game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::Pass);
    assert!(indexed.snapshot() == game.snapshot());
    assert_eq!(
        game.observe(victim).players[victim.index()].untap_steps_to_skip,
        1
    );
    assert!(game.object_view(land).tapped);

    for turn in 0..4 {
        approach_next_turn(&mut game);
        act(&mut game, Action::Pass);
        let (skips, tapped) = match turn {
            0 => (1, true),
            1 | 2 => (0, true),
            _ => (0, false),
        };
        assert_eq!(
            game.observe(victim).players[victim.index()].untap_steps_to_skip,
            skips
        );
        assert_eq!(game.object_view(land).tapped, tapped);
    }
}

const LIMIT_BY_LANDS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentNoncreatureSpellManaValueLimitedByLands],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::NoManaSpent,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterRelated],
    }],
    ..CardRules::EMPTY
};

const CREATURE_SPELLS_ONLY: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControllerCannotCastNoncreatureSpells],
    }],
    ..CardRules::EMPTY
};

const DOUBLE_X: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(1)]),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const fn test_activation(targets: TargetPlan, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        targets,
        program,
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::ZERO,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }
}

const CAST_ROUTES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        test_activation(
            TargetPlan::NONE,
            &[Instruction::CastFilteredHandFree(CastFilter::Any)],
        ),
        test_activation(TargetPlan::NONE, &[Instruction::ExileTopMayCastPaid]),
        test_activation(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions::NONE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};

fn activate_cast_route(game: &mut Game, source: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn opposing_noncreature_casts_use_live_lands_and_every_printed_x_symbol() {
    let provider = named("Hill Giant");
    let double_x = named("Giant Growth");
    let _rules = fixture_rules::activate(&[(provider, &LIMIT_BY_LANDS), (double_x, &DOUBLE_X)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let limiter = spawn(&mut game, opponent, provider, Zone::Battlefield);
        let spell = spawn(&mut game, player, double_x, Zone::Hand);
        let expensive = put(&mut game, player, "Divination", Zone::Hand);
        let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
        let announce = Action::AnnounceCast { card: spell };
        reject(&mut game, announce.clone());
        reject(&mut game, Action::AnnounceCast { card: expensive });
        assert!(
            game.legal_actions()
                .contains(&Action::AnnounceCast { card: creature })
        );

        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        game.state.objects[land as usize].tapped = true;
        let second = put(&mut game, opponent, "Island", Zone::Battlefield);
        let third = put(&mut game, opponent, "Forest", Zone::Battlefield);
        let mut one_land = game.clone();
        act(&mut one_land, announce.clone());
        assert_eq!(
            one_land.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum: 0,
            }]
        );

        for id in [second, third] {
            game.change_controller(game.object_ref(id), player);
        }
        assert!(
            game.legal_actions()
                .contains(&Action::AnnounceCast { card: expensive })
        );
        act(&mut game, announce.clone());
        assert_eq!(
            game.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum: 1,
            }]
        );
        reject(&mut game, Action::ChooseX { value: 2 });
        let declaration = Action::ChooseX { value: 1 };
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == declaration)
            .unwrap();
        let mut branch = game.clone();
        branch.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, declaration.clone());
        assert!(branch.snapshot() == game.snapshot());
        branch.restore(&saved).unwrap();
        act(&mut branch, declaration);
        assert!(branch.snapshot() == game.snapshot());
        pay(&mut game);
        assert_eq!(game.state.stack.last().unwrap().mana_value(), 3);
        assert_eq!(game.state.stack.len(), 1);

        game.change_controller(game.object_ref(limiter), player);
        let another = spawn(&mut game, player, double_x, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: another });
        assert!(game.x_choice().unwrap().intervals[0].maximum > 1);
    }
}

#[test]
fn opposing_land_limit_applies_to_free_and_paid_casts_during_resolution() {
    let player = Player::P0;
    let provider = named("Hill Giant");
    let caster = named("Grizzly Bears");
    let card = named("Giant Growth");
    let _rules = fixture_rules::activate(&[
        (provider, &LIMIT_BY_LANDS),
        (caster, &CAST_ROUTES),
        (card, &DOUBLE_X),
    ]);
    let mut game = scenario(player);
    spawn(&mut game, player.other(), provider, Zone::Battlefield);
    let source = spawn(&mut game, player, caster, Zone::Battlefield);
    let free = spawn(&mut game, player, card, Zone::Hand);
    let paid = spawn(&mut game, player, card, Zone::Library);
    let free_action = Action::CastFreeDuringResolution {
        object: game.object_ref(free),
        face: CastFace::Normal,
    };

    let mut zero_lands = game.clone();
    activate_cast_route(&mut zero_lands, source, 0, None);
    pass_pair(&mut zero_lands);
    reject(&mut zero_lands, free_action.clone());

    for _ in 0..3 {
        put(&mut game, player, "Forest", Zone::Battlefield);
    }
    activate_cast_route(&mut game, source, 0, None);
    pass_pair(&mut game);
    act(&mut game, free_action);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let free_item = game
        .state
        .stack
        .iter()
        .find(|item| item.source.is_some_and(|source| source.id == free))
        .unwrap();
    assert_eq!(free_item.mana_value(), 1);
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(free).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 20);

    activate_cast_route(&mut game, source, 1, None);
    pass_pair(&mut game);
    let object = game.object_ref(paid);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    assert_eq!(
        game.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 1,
        }]
    );
    reject(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, Action::ChooseX { value: 1 });
    pay(&mut game);
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(paid).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 21);
}

#[test]
fn controller_cast_ban_preserves_land_plays_activations_and_direct_stack_copies() {
    let player = Player::P0;
    let provider = named("Hill Giant");
    let caster = named("Grizzly Bears");
    let _rules =
        fixture_rules::activate(&[(provider, &CREATURE_SPELLS_ONLY), (caster, &CAST_ROUTES)]);
    let mut game = scenario(player);
    let limiter = spawn(&mut game, player, provider, Zone::Battlefield);
    let source = spawn(&mut game, player, caster, Zone::Battlefield);
    let own = put(&mut game, player, "Opt", Zone::Hand);
    let opponent = put(&mut game, player.other(), "Opt", Zone::Hand);
    let forest = put(&mut game, player, "Forest", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: own });
    act(&mut game, Action::PlayLand { card: forest });
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);

    activate_cast_route(&mut game, source, 0, None);
    pass_pair(&mut game);
    let object = game.object_ref(own);
    reject(
        &mut game,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }

    act(&mut game, Action::Pass);
    cast(&mut game, opponent, None);
    act(&mut game, Action::Pass);
    activate_cast_route(&mut game, source, 2, Some(Target::Spell(opponent)));
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.controller, player);

    game.change_controller(game.object_ref(limiter), player.other());
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: own })
    );
}

const OPPOSING_COST_INCREASES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OpponentSpellTaxDuringOwnTurn(1),
            StaticAbilityFragment::OpponentNonmanaActivationTaxDuringOwnTurn(1),
        ],
    }],
    ..CardRules::EMPTY
};

const ACTIVATIONS_WITHOUT_MANA: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        test_activation(TargetPlan::NONE, &[Instruction::gain_life(1)]),
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            cost: ActivationCost {
                discard: true,
                ..ActivationCost::ZERO
            },
            ..test_activation(TargetPlan::NONE, &[Instruction::gain_life(1)])
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn opposing_nonmana_activations_pay_each_own_turn_tax_and_mana_abilities_are_exempt() {
    let taxer = named("Hill Giant");
    let activist = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[
        (taxer, &OPPOSING_COST_INCREASES),
        (activist, &ACTIVATIONS_WITHOUT_MANA),
    ]);
    for active in [Player::P0, Player::P1] {
        let actor = active.other();
        let mut game = scenario(active);
        let first = spawn(&mut game, active, taxer, Zone::Battlefield);
        let second = spawn(&mut game, active, taxer, Zone::Battlefield);
        spawn(&mut game, actor, taxer, Zone::Battlefield);
        let permanent = spawn(&mut game, actor, activist, Zone::Battlefield);
        let hand = spawn(&mut game, actor, activist, Zone::Hand);
        let forest = put(&mut game, actor, "Forest", Zone::Battlefield);
        let backup = put(&mut game, actor, "Forest", Zone::Battlefield);
        let spell = put(&mut game, actor, "Opt", Zone::Hand);
        game.state.players[actor.index()].mana = [0; 6];
        act(&mut game, Action::Pass);
        let activate = Action::AnnounceActivate {
            card: permanent,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let from_hand = Action::AnnounceActivate {
            card: hand,
            ability: 1,
            counter_payment: Counters::default(),
        };
        let mut one_land = game.clone();
        one_land.state.objects[backup as usize].tapped = true;
        reject(&mut one_land, activate.clone());
        reject(&mut one_land, from_hand.clone());
        one_land.state.players[actor.index()].mana[1] = 1;
        reject(&mut one_land, Action::AnnounceCast { card: spell });
        assert!(
            one_land
                .legal_actions()
                .contains(&Action::TapMana { card: forest })
        );

        let mut hand_branch = game.clone();
        act(&mut hand_branch, from_hand);
        assert_eq!(
            hand_branch
                .state
                .announcing
                .as_ref()
                .unwrap()
                .total_cost
                .unwrap()
                .generic,
            2
        );
        for card in [forest, backup] {
            act(&mut hand_branch, Action::TapMana { card });
        }
        pay(&mut hand_branch);
        assert_eq!(hand_branch.object_view(hand).zone, Zone::Graveyard);

        act(&mut game, activate.clone());
        assert_eq!(
            game.state
                .announcing
                .as_ref()
                .unwrap()
                .total_cost
                .unwrap()
                .generic,
            2
        );
        game.move_object(first, Zone::Graveyard);
        game.change_controller(game.object_ref(second), actor);
        for card in [forest, backup] {
            act(&mut game, Action::TapMana { card });
        }
        reject(
            &mut game,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 1, 0],
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[actor.index()].life, 21);
        assert_eq!(game.state.players[actor.index()].mana, [0; 6]);
        act(&mut game, Action::Pass);
        assert!(game.legal_actions().contains(&activate));
    }
}

const PROTECT_DEFENDER_SEAT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::TaxAttacksAgainstControllerUntilNextTurn(2)],
    }],
    ..CardRules::EMPTY
};

fn start_attack_declaration(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

#[test]
fn temporary_attack_taxes_protect_the_resolving_seat_and_its_walkers_until_its_turn() {
    let spirit = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(spirit, &PROTECT_DEFENDER_SEAT)]);
    for defender in [Player::P0, Player::P1] {
        let attacker = defender.other();
        let mut game = scenario(defender);
        let first = spawn(&mut game, defender, spirit, Zone::Hand);
        cast(&mut game, first, None);
        settle(&mut game);
        game.move_object(first, Zone::Graveyard);

        let second = spawn(&mut game, defender, spirit, Zone::Hand);
        cast(&mut game, second, None);
        pass_pair(&mut game);
        assert!(matches!(
            game.state.stack.last().unwrap().kind,
            StackKind::TriggeredAbility { .. }
        ));
        game.change_controller(game.object_ref(second), attacker);
        settle(&mut game);

        let creature = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
        let walker_attacker = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
        let battle_attacker = put(&mut game, attacker, "Goblin Piker", Zone::Battlefield);
        let walker = put(
            &mut game,
            defender,
            "Oko, the Ringleader",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 5);
        let walker = game.object_ref(walker);
        let battle = spawn(
            &mut game,
            attacker,
            named("@fixture/siege-front"),
            Zone::Battlefield,
        );
        game.add_counter(battle, CounterKind::Defense, 9);
        let battle = game.object_ref(battle);
        game.set_battle_protector(battle, defender);

        approach_next_turn(&mut game);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.active, attacker);
        let mut taxes = [0; 2];
        taxes[defender.index()] = 4;
        assert_eq!(
            game.observe(attacker).attack_taxes_until_next_turn,
            Some(taxes)
        );

        let attack_player = Action::Attack { card: creature };
        let attack_walker = Action::AttackPlaneswalker {
            card: walker_attacker,
            defender: walker,
        };
        let attack_battle = Action::AttackBattle {
            card: battle_attacker,
            defender: battle,
        };
        start_attack_declaration(&mut game);
        let mut battle_only = game.clone();
        act(&mut battle_only, attack_battle.clone());
        act(&mut battle_only, Action::FinishAttackers);
        assert!(battle_only.observe(attacker).attack_payment.is_none());

        game.state.players[attacker.index()].mana = [0, 0, 0, 0, 8, 0];
        act(&mut game, attack_player.clone());
        act(&mut game, attack_walker);
        act(&mut game, attack_battle);
        let selected = game.state.selected_attackers.clone();
        act(&mut game, Action::FinishAttackers);
        assert_eq!(game.observe(attacker).attack_payment.unwrap().generic, 8);
        let paying = game.snapshot();
        let mut aborted = game.clone();
        act(&mut aborted, Action::AbortAttackPayment);
        assert_eq!(aborted.state.pending, Pending::Attackers);
        assert_eq!(aborted.state.selected_attackers, selected);
        assert_eq!(
            aborted.observe(attacker).attack_taxes_until_next_turn,
            Some(taxes)
        );
        for card in [creature, walker_attacker, battle_attacker] {
            assert!(!aborted.object_view(card).tapped);
        }

        reject(
            &mut game,
            Action::PayAttackCost {
                payment: [0, 0, 0, 0, 7, 0],
            },
        );
        let pay_full = Action::PayAttackCost {
            payment: [0, 0, 0, 0, 8, 0],
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == pay_full)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(attacker, game.revision(), index)
            .unwrap();
        act(&mut game, pay_full.clone());
        assert!(indexed.snapshot() == game.snapshot());
        indexed.restore(&paying).unwrap();
        act(&mut indexed, pay_full);
        assert!(indexed.snapshot() == game.snapshot());
        assert_eq!(game.observe(defender).attackers.len(), 3);

        approach_next_turn(&mut game);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.active, defender);
        assert!(
            game.observe(attacker)
                .attack_taxes_until_next_turn
                .is_none()
        );
        approach_next_turn(&mut game);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.active, attacker);
        start_attack_declaration(&mut game);
        act(&mut game, attack_player);
        act(&mut game, Action::FinishAttackers);
        assert!(game.observe(attacker).attack_payment.is_none());
    }
}

const TWO_BLOCKS: CardRules = CardRules {
    effect: Effect::Creature(3, 8),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(Some(1))],
    }],
    ..CardRules::EMPTY
};

const MUST_BE_BLOCKED: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MustBeBlocked],
    }],
    ..CardRules::EMPTY
};

const MANDATORY_MENACE_WITH_TAX: CardRules = CardRules {
    keywords: Keywords::MENACE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::MustBeBlocked,
            StaticAbilityFragment::BlockTaxWhileAttacking(1),
        ],
    }],
    ..MUST_BE_BLOCKED
};

fn attack_all(game: &mut Game, attackers: &[CardId]) {
    start_attack_declaration(game);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    pass_pair(game);
    assert_eq!(game.state.pending, Pending::Blockers);
}

#[test]
fn a_two_capacity_blocker_has_distinct_pairs_and_one_defending_damage_allocation() {
    let knight = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(knight, &TWO_BLOCKS)]);
    for attacker in [Player::P0, Player::P1] {
        let defender = attacker.other();
        let mut game = scenario(attacker);
        let first = put(&mut game, attacker, "Goblin Piker", Zone::Battlefield);
        let second = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
        let third = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
        let blocker = spawn(&mut game, defender, knight, Zone::Battlefield);
        let ordinary = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
        attack_all(&mut game, &[first, second, third]);
        let by_knight = |attacker| Action::Block { blocker, attacker };

        let mut ordinary_branch = game.clone();
        act(
            &mut ordinary_branch,
            Action::Block {
                blocker: ordinary,
                attacker: first,
            },
        );
        reject(
            &mut ordinary_branch,
            Action::Block {
                blocker: ordinary,
                attacker: second,
            },
        );

        for attacker in [first, second] {
            act(&mut ordinary_branch, by_knight(attacker));
        }
        act(&mut ordinary_branch, Action::FinishBlockers);
        pass_pair(&mut ordinary_branch);
        assert_eq!(ordinary_branch.actor(), Some(attacker));
        let attacking_assignment = ordinary_branch.damage_assignment_range().unwrap();
        assert_eq!(
            attacking_assignment.source,
            ordinary_branch.object_ref(first)
        );
        act(
            &mut ordinary_branch,
            Action::AssignDamage {
                target: attacking_assignment.target,
                amount: 0,
            },
        );
        assert_eq!(ordinary_branch.actor(), Some(defender));
        assert_eq!(
            ordinary_branch.damage_assignment_range().unwrap().source,
            ordinary_branch.object_ref(blocker),
        );

        act(&mut game, by_knight(first));
        reject(&mut game, by_knight(first));
        act(&mut game, by_knight(second));
        reject(&mut game, by_knight(third));
        assert_eq!(game.observe(defender).blocking, [blocker]);
        assert_eq!(
            game.observe(defender).blocks,
            [(blocker, first), (blocker, second)]
        );
        assert!(game.observe(attacker).blocks.is_empty());
        act(&mut game, Action::FinishBlockers);
        assert_eq!(game.state.blocking.as_slice(), [blocker]);
        pass_pair(&mut game);

        assert_eq!(game.actor(), Some(defender));
        let range = game.damage_assignment_range().unwrap();
        assert_eq!(range.source, game.object_ref(blocker));
        assert_eq!(range.target, Target::Card(first));
        assert_eq!((range.minimum, range.maximum), (0, 3));
        assert!(game.observe(attacker).damage_assignment.is_none());
        assert_eq!(game.observe(defender).damage_assignment, Some(range));
        reject(
            &mut game,
            Action::AssignDamage {
                target: Target::Card(first),
                amount: 4,
            },
        );
        reject(
            &mut game,
            Action::AssignDamage {
                target: Target::Card(second),
                amount: 1,
            },
        );

        let assign = Action::AssignDamage {
            target: Target::Card(first),
            amount: 1,
        };
        let saved = game.snapshot();
        let position = game
            .legal_actions()
            .iter()
            .position(|a| *a == assign)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(defender, game.revision(), position)
            .unwrap();
        act(&mut game, assign.clone());
        assert!(game.snapshot() == indexed.snapshot());
        indexed.restore(&saved).unwrap();
        act(&mut indexed, assign);
        assert!(game.snapshot() == indexed.snapshot());
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
        assert_eq!(game.object_view(blocker).damage, 4);
        assert_eq!(game.state.players[defender.index()].life, 17);
    }
}

#[test]
fn two_capacity_blockers_satisfy_requirements_without_filling_menace_twice_themselves() {
    let knight = named("Grizzly Bears");
    let mandatory = named("Hill Giant");
    let menace = named("Goblin Piker");
    let _rules = fixture_rules::activate(&[
        (knight, &TWO_BLOCKS),
        (mandatory, &MUST_BE_BLOCKED),
        (menace, &MANDATORY_MENACE_WITH_TAX),
    ]);
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut untaxed = scenario(attacker);
    let first = spawn(&mut untaxed, attacker, mandatory, Zone::Battlefield);
    let second = spawn(&mut untaxed, attacker, mandatory, Zone::Battlefield);
    let blocker = spawn(&mut untaxed, defender, knight, Zone::Battlefield);
    attack_all(&mut untaxed, &[first, second]);
    reject(&mut untaxed, Action::FinishBlockers);
    act(
        &mut untaxed,
        Action::Block {
            blocker,
            attacker: first,
        },
    );
    reject(&mut untaxed, Action::FinishBlockers);
    act(
        &mut untaxed,
        Action::Block {
            blocker,
            attacker: second,
        },
    );
    act(&mut untaxed, Action::FinishBlockers);

    let mut taxed = scenario(attacker);
    let left = spawn(&mut taxed, attacker, menace, Zone::Battlefield);
    let right = spawn(&mut taxed, attacker, menace, Zone::Battlefield);
    let knight_a = spawn(&mut taxed, defender, knight, Zone::Battlefield);
    let mut solitary = taxed.clone();
    attack_all(&mut solitary, &[left]);
    reject(
        &mut solitary,
        Action::Block {
            blocker: knight_a,
            attacker: left,
        },
    );

    let knight_b = spawn(&mut taxed, defender, knight, Zone::Battlefield);
    attack_all(&mut taxed, &[left, right]);
    taxed.state.players[defender.index()].mana = [0, 0, 0, 0, 4, 0];
    for attacker in [left, right] {
        act(
            &mut taxed,
            Action::Block {
                blocker: knight_a,
                attacker,
            },
        );
    }
    reject(&mut taxed, Action::FinishBlockers);
    for attacker in [right, left] {
        act(
            &mut taxed,
            Action::Block {
                blocker: knight_b,
                attacker,
            },
        );
    }
    act(&mut taxed, Action::FinishBlockers);
    assert_eq!(taxed.observe(defender).block_payment.unwrap().generic, 4);
    act(
        &mut taxed,
        Action::PayBlockCost {
            payment: [0, 0, 0, 0, 4, 0],
        },
    );
    assert_eq!(taxed.observe(attacker).blocking, [knight_a, knight_b]);
    assert_eq!(taxed.observe(attacker).blocks.len(), 4);
}

#[test]
fn a_two_capacity_blocker_assigns_in_first_strike_and_rechecks_survivors_for_double_strike() {
    const FIRST: CardRules = CardRules {
        keywords: Keywords::FIRST_STRIKE,
        ..TWO_BLOCKS
    };
    const DOUBLE: CardRules = CardRules {
        keywords: Keywords::DOUBLE_STRIKE,
        ..TWO_BLOCKS
    };
    let knight = named("Grizzly Bears");
    let attacker = Player::P0;
    let defender = attacker.other();
    for (rules, double) in [(&FIRST, false), (&DOUBLE, true)] {
        let _rules = fixture_rules::activate(&[(knight, rules)]);
        let mut game = scenario(attacker);
        let first = put(&mut game, attacker, "Goblin Piker", Zone::Battlefield);
        let second = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
        let blocker = spawn(&mut game, defender, knight, Zone::Battlefield);
        attack_all(&mut game, &[first, second]);
        for attacker in [first, second] {
            act(&mut game, Action::Block { blocker, attacker });
        }
        act(&mut game, Action::FinishBlockers);
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::FirstStrikeDamage);
        assert_eq!(game.actor(), Some(defender));
        act(
            &mut game,
            Action::AssignDamage {
                target: Target::Card(first),
                amount: 1,
            },
        );
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(game.object_view(second).damage, 2);
        assert_eq!(game.object_view(blocker).damage, 0);

        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::CombatDamage);
        assert!(game.damage_assignment_range().is_none());
        assert_eq!(
            game.object_view(second).zone,
            if double {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(game.object_view(blocker).damage, 3);
    }
}

const EXCHANGE_SOURCE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 5,
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        sorcery: true,
        ..test_activation(
            TargetPlan::Single(TargetSpec::one(TargetRule::NONLAND_PERMANENT)),
            &[Instruction::ExchangeControlSourceAndTarget],
        )
    }],
    ..CardRules::EMPTY
};

#[test]
fn source_exchange_uses_two_exact_live_incarnations_and_current_controllers() {
    let source_card = named("Phyrexian Arena");
    let _rules = fixture_rules::activate(&[(source_card, &EXCHANGE_SOURCE)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, source_card, Zone::Battlefield);
        let theirs = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let ours = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
        let start = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let mut off_time = game.clone();
        off_time.state.step = Step::End;
        reject(&mut off_time, start.clone());

        act(&mut game, start);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        let chosen = game.clone();
        for target in [source, ours] {
            let mut same_controller = chosen.clone();
            act(
                &mut same_controller,
                Action::ChooseTarget {
                    target: Target::Card(target),
                },
            );
            pay(&mut same_controller);
            settle(&mut same_controller);
            assert_eq!(same_controller.object_view(source).controller, player);
            assert_eq!(same_controller.object_view(target).controller, player);
        }

        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(theirs),
            },
        );
        pay(&mut game);
        let mut third_effect = game.clone();
        third_effect.change_controller(third_effect.object_ref(source), opponent);
        third_effect.change_controller(third_effect.object_ref(theirs), player);
        settle(&mut third_effect);
        assert_eq!(third_effect.object_view(source).controller, player);
        assert_eq!(third_effect.object_view(theirs).controller, opponent);

        for departed in [source, theirs] {
            let mut blinked = game.clone();
            let former = blinked.object_ref(departed);
            blinked.move_object(departed, Zone::Exile);
            blinked.move_object(departed, Zone::Battlefield);
            assert_ne!(blinked.object_ref(departed), former);
            settle(&mut blinked);
            assert_eq!(blinked.object_view(source).controller, player);
            assert_eq!(blinked.object_view(theirs).controller, opponent);
        }

        settle(&mut game);
        assert_eq!(game.object_view(source).controller, opponent);
        assert_eq!(game.object_view(theirs).controller, player);
        assert_eq!(game.object_view(source).owner, player);
        assert_eq!(game.object_view(theirs).owner, opponent);
    }
}

const SHUFFLE_BOTH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ShuffleHandAndGraveyardThenDraw {
                players: PlayerSet::Each,
                amount: 3,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};

const SHUFFLE_TARGET_GRAVEYARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
        &[
            Instruction::ShuffleGraveyardIntoLibrary(PlayerSet::Targeted),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn both_players_shuffle_before_the_first_private_draw_and_finish_in_turn_order() {
    let spell_card = named("Quick Study");
    let _rules = fixture_rules::activate(&[(spell_card, &SHUFFLE_BOTH)]);
    for active in [Player::P0, Player::P1] {
        let caster = active.other();
        let mut game = scenario(active);
        put(
            &mut game,
            active,
            "Lorehold, the Historian",
            Zone::Battlefield,
        );
        for id in game.state.players[active.index()].library.clone() {
            game.move_object(id, Zone::Exile);
        }
        for _ in 0..8 {
            put(&mut game, active, "Opt", Zone::Library);
        }
        let incoming = [Player::P0, Player::P1].map(|player| {
            [
                put(&mut game, player, "Opt", Zone::Hand),
                put(&mut game, player, "Shock", Zone::Graveyard),
            ]
        });
        let spell = spawn(&mut game, caster, spell_card, Zone::Hand);
        let mut rng = game.state.rng;
        let mut libraries = [Player::P0, Player::P1]
            .map(|player| game.state.players[player.index()].library.to_vec());
        for player in [active, caster] {
            let library = &mut libraries[player.index()];
            library.extend(incoming[player.index()]);
            rng.shuffle(library);
        }

        act(&mut game, Action::Pass);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(active));
        assert!(matches!(game.state.pending, Pending::MiracleReveal { .. }));
        assert_eq!(game.state.rng, rng);
        let drawn = libraries[active.index()].pop().unwrap();
        assert_eq!(game.object_view(drawn).zone, Zone::Hand);
        assert!(
            !game
                .observe(caster)
                .objects
                .iter()
                .any(|object| object.id == drawn)
        );
        assert_eq!(
            &game.state.players[active.index()].library[..],
            libraries[active.index()]
        );
        assert_eq!(
            &game.state.players[caster.index()].library[..],
            libraries[caster.index()]
        );
        assert_eq!(game.state.players[caster.index()].cards_drawn_this_turn, 0);
        for id in incoming[caster.index()] {
            assert_eq!(game.object_view(id).zone, Zone::Library);
        }
        assert_eq!(game.object_view(spell).zone, Zone::Stack);

        let saved = game.snapshot();
        let decline = Action::DeclineMiracle;
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == decline)
            .unwrap();
        let mut fork = game.clone();
        fork.apply_index(active, game.revision(), index).unwrap();
        act(&mut game, decline.clone());
        assert!(game.snapshot() == fork.snapshot());
        fork.restore(&saved).unwrap();
        act(&mut fork, decline);
        assert!(game.snapshot() == fork.snapshot());
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
        for player in [active, caster] {
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
        }
        assert_eq!(game.state.rng, rng);
        let active_length = libraries[active.index()].len() - 2;
        libraries[active.index()].truncate(active_length);
        let caster_length = libraries[caster.index()].len() - 3;
        libraries[caster.index()].truncate(caster_length);
        assert_eq!(
            &game.state.players[active.index()].library[..],
            libraries[active.index()]
        );
        assert_eq!(
            &game.state.players[caster.index()].library[..],
            libraries[caster.index()]
        );
    }
}

#[test]
fn a_targeted_graveyard_shuffle_includes_empty_graveyards_and_draws_for_the_caster() {
    let spell_card = named("Divination");
    let _rules = fixture_rules::activate(&[(spell_card, &SHUFFLE_TARGET_GRAVEYARD)]);
    for target_has_cards in [false, true] {
        let caster = Player::P0;
        let target = caster.other();
        let mut game = scenario(caster);
        let own = put(&mut game, caster, "Shock", Zone::Graveyard);
        let known = put(&mut game, target, "Island", Zone::Library);
        game.remember_library_top(target, game.object_ref(known));
        let graveyard_card =
            target_has_cards.then(|| put(&mut game, target, "Opt", Zone::Graveyard));
        let mut expected = game.state.players[target.index()].library.to_vec();
        expected.extend(graveyard_card);
        let mut rng = game.state.rng;
        rng.shuffle(&mut expected);
        let spell = spawn(&mut game, caster, spell_card, Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(target)));
        settle(&mut game);

        assert_eq!(game.state.rng, rng);
        assert_eq!(&game.state.players[target.index()].library[..], expected);
        assert!(game.observe(caster).known_library_top[target.index()].is_none());
        assert_eq!(game.object_view(own).zone, Zone::Graveyard);
        assert_eq!(game.state.players[caster.index()].cards_drawn_this_turn, 1);
        assert_eq!(game.state.players[target.index()].cards_drawn_this_turn, 0);
    }
}

const NAME_COHORT_EXILE: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object(ObjectTarget {
            nonland: true,
            ..ObjectTarget::OPPONENTS
        }))),
        program: &[Instruction::ExileTargetAndMatchingNonlandsUntilSourceLeaves],
    }],
    ..CardRules::EMPTY
};

#[test]
fn matching_nonland_exile_uses_the_live_target_name_controller_and_exact_source() {
    let deputy = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(deputy, &NAME_COHORT_EXILE)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, deputy, Zone::Hand);
        let target = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let borrowed = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.change_controller(game.object_ref(borrowed), opponent);
        game.state.objects[borrowed as usize].gained_keywords = Keywords::HEXPROOF;
        let unrelated = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let recipe = game.copiable_recipe(game.object_ref(target));
        let token = game.state.objects.len() as CardId;
        game.stage_copy_recipes(opponent, vec![recipe], 1, false);
        game.advance_entries();
        assert!(game.state.objects[token as usize].is_token());

        cast(&mut game, source, None);
        pass_pair(&mut game);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(own),
            },
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(borrowed),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        let source_ref = game.object_ref(source);

        for departed in [source, target] {
            let mut blinked = game.clone();
            blinked.move_object(departed, Zone::Exile);
            if departed == target {
                blinked.move_object(departed, Zone::Battlefield);
            }
            settle(&mut blinked);
            assert_eq!(blinked.object_view(borrowed).zone, Zone::Battlefield);
            assert_eq!(blinked.object_view(token).zone, Zone::Battlefield);
            assert!(blinked.state.exile_links.is_empty());
        }

        let mut phased = game.clone();
        phased.phase_out_batch(&[source]);
        settle(&mut phased);
        assert_eq!(phased.object_view(borrowed).zone, Zone::Exile);

        settle(&mut game);
        for card in [target, borrowed] {
            assert_eq!(game.object_view(card).zone, Zone::Exile);
            assert!(
                game.state
                    .exile_links
                    .iter()
                    .any(|row| { row.source == source_ref && row.exiled == game.object_ref(card) })
            );
        }
        assert_eq!(game.object_view(token).zone, Zone::Outside);
        for card in [own, unrelated] {
            assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        }
        game.move_object(source, Zone::Graveyard);
        game.advance_entries();
        for (card, owner) in [(target, opponent), (borrowed, player)] {
            assert_eq!(game.object_view(card).zone, Zone::Battlefield);
            assert_eq!(game.object_view(card).controller, owner);
        }
        assert_eq!(game.object_view(token).zone, Zone::Outside);
    }
}

const EXILED_SIZE: ScalingModifier =
    ScalingModifier::source(StatValue::ReturnLinkedExileCardCount, 2, 2);

const EXILE_OWN_SUBSET: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(EXILED_SIZE)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileControlledUntilSourceLeaves {
                excluded_subtype: None,
            },
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                tokens: Some(false),
                ..SacrificeFilter::OTHER_CREATURE
            },
            amount: AmountValue::Fixed(0),
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn exiling_a_controlled_nontoken_subset_counts_only_live_return_linked_cards() {
    let battlement = named("Serra Angel");
    let _rules = fixture_rules::activate(&[(battlement, &EXILE_OWN_SUBSET)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[own as usize].gained_keywords = Keywords::HEXPROOF;
    let borrowed = put(&mut game, other, "Hill Giant", Zone::Battlefield);
    game.change_controller(game.object_ref(borrowed), player);
    let unrelated = put(&mut game, other, "Divination", Zone::Exile);
    let enemy = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    let generate = put(&mut game, player, "Dragon Fodder", Zone::Hand);
    cast(&mut game, generate, None);
    settle(&mut game);
    let token = game
        .observe(player)
        .objects
        .into_iter()
        .find(|object| object.zone == Zone::Battlefield && object.is_token())
        .unwrap()
        .id;
    let source = spawn(&mut game, player, battlement, Zone::Hand);
    let same_definition = spawn(&mut game, player, battlement, Zone::Battlefield);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let choose = |g: &Game, card| Action::ChooseEffectObject {
        object: g.object_ref(card),
    };
    for invalid in [source, enemy, token] {
        let action = choose(&game, invalid);
        reject(&mut game, action);
    }

    let mut empty = game.clone();
    act(&mut empty, Action::FinishEffectChoice);
    assert_eq!(stats(&empty, source), (4, 5));
    for card in [own, borrowed] {
        let action = choose(&game, card);
        act(&mut game, action);
    }
    act(&mut game, Action::FinishEffectChoice);
    settle(&mut game);
    assert_eq!(stats(&game, source), (8, 9));
    assert_eq!(stats(&game, same_definition), (4, 5));
    assert_eq!(game.object_view(unrelated).zone, Zone::Exile);

    game.phase_out_batch(&[source]);
    assert_eq!(game.object_view(borrowed).zone, Zone::Exile);
    game.phase_in_for_untap(player);
    assert_eq!(stats(&game, source), (8, 9));
    game.change_controller(game.object_ref(source), other);
    assert_eq!(stats(&game, source), (8, 9));
    let original = game.object_ref(own);
    game.move_object(own, Zone::Graveyard);
    game.move_object(own, Zone::Exile);
    assert_ne!(game.object_ref(own), original);
    assert_eq!(stats(&game, source), (6, 7));

    game.move_object(source, Zone::Graveyard);
    game.advance_entries();
    assert_eq!(game.object_view(own).zone, Zone::Exile);
    assert_eq!(game.object_view(borrowed).zone, Zone::Battlefield);
    assert_eq!(game.object_view(borrowed).controller, other);
}

const TRAMPLE_ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
const ORDINARY_ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    ..CardRules::EMPTY
};
const DEATHTOUCH_ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(1, 6),
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
const TWO_SMALL_BLOCKS: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    ..TWO_BLOCKS
};

fn double_blocks(game: &mut Game, attackers: [CardId; 2], blockers: &[CardId]) {
    attack_all(game, &attackers);
    for &blocker in blockers {
        for attacker in attackers {
            act(game, Action::Block { blocker, attacker });
        }
    }
    act(game, Action::FinishBlockers);
    pass_pair(game);
}

#[test]
fn a_forced_shared_blocker_hit_covers_trample_in_either_attack_order() {
    let knight = named("Grizzly Bears");
    let trample = named("Hill Giant");
    let ally = named("Goblin Piker");
    for ally_rules in [&ORDINARY_ATTACKER, &DEATHTOUCH_ATTACKER] {
        let _rules = fixture_rules::activate(&[
            (knight, &TWO_SMALL_BLOCKS),
            (trample, &TRAMPLE_ATTACKER),
            (ally, ally_rules),
        ]);
        for attacker in [Player::P0, Player::P1] {
            let defender = attacker.other();
            for reverse in [false, true] {
                let mut game = scenario(attacker);
                let trampler = spawn(&mut game, attacker, trample, Zone::Battlefield);
                let partner = spawn(&mut game, attacker, ally, Zone::Battlefield);
                let blocker = spawn(&mut game, defender, knight, Zone::Battlefield);
                let attackers = if reverse {
                    [partner, trampler]
                } else {
                    [trampler, partner]
                };
                double_blocks(&mut game, attackers, &[blocker]);
                let range = game.damage_assignment_range().unwrap();
                assert_eq!(range.source, game.object_ref(trampler));
                assert_eq!(range.target, Target::Card(blocker));
                assert_eq!((range.minimum, range.maximum), (0, 4));
                act(
                    &mut game,
                    Action::AssignDamage {
                        target: range.target,
                        amount: 0,
                    },
                );
                let defend = game.damage_assignment_range().unwrap();
                act(
                    &mut game,
                    Action::AssignDamage {
                        target: defend.target,
                        amount: 0,
                    },
                );
                assert_eq!(game.state.players[defender.index()].life, 16);
                assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
            }
        }
    }
}

#[test]
fn two_tramplers_reserve_exact_lethal_damage_and_restore_either_spill() {
    let knight = named("Grizzly Bears");
    let trample = named("Hill Giant");
    let _rules =
        fixture_rules::activate(&[(knight, &TWO_SMALL_BLOCKS), (trample, &TRAMPLE_ATTACKER)]);
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let first = spawn(&mut game, attacker, trample, Zone::Battlefield);
    let second = spawn(&mut game, attacker, trample, Zone::Battlefield);
    let blocker = spawn(&mut game, defender, knight, Zone::Battlefield);
    double_blocks(&mut game, [second, first], &[blocker]);
    let range = game.damage_assignment_range().unwrap();
    assert_eq!(range.source, game.object_ref(first));
    assert_eq!((range.minimum, range.maximum), (0, 4));
    assert!(game.observe(defender).damage_assignment.is_none());
    let zero = Action::AssignDamage {
        target: range.target,
        amount: 0,
    };
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == zero)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(attacker, game.revision(), index)
        .unwrap();
    act(&mut game, zero.clone());
    assert!(game.snapshot() == indexed.snapshot());
    let range = game.damage_assignment_range().unwrap();
    assert_eq!(range.source, game.object_ref(second));
    assert_eq!((range.minimum, range.maximum), (3, 4));
    reject(&mut game, zero);
    act(
        &mut game,
        Action::AssignDamage {
            target: range.target,
            amount: 3,
        },
    );
    let defend = game.damage_assignment_range().unwrap();
    act(
        &mut game,
        Action::AssignDamage {
            target: defend.target,
            amount: 0,
        },
    );
    assert_eq!(game.state.players[defender.index()].life, 15);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);

    game.restore(&before).unwrap();
    act(
        &mut game,
        Action::AssignDamage {
            target: range.target,
            amount: 3,
        },
    );
    let range = game.damage_assignment_range().unwrap();
    assert_eq!((range.minimum, range.maximum), (0, 4));
    act(
        &mut game,
        Action::AssignDamage {
            target: range.target,
            amount: 0,
        },
    );
    let defend = game.damage_assignment_range().unwrap();
    act(
        &mut game,
        Action::AssignDamage {
            target: defend.target,
            amount: 0,
        },
    );
    assert_eq!(game.state.players[defender.index()].life, 15);
}

#[test]
fn multiple_shared_blockers_reserve_from_one_future_trampler_budget() {
    const LARGE_TRAMPLER: CardRules = CardRules {
        effect: Effect::Creature(7, 6),
        ..TRAMPLE_ATTACKER
    };
    let knight = named("Grizzly Bears");
    let large = named("Bear Cub");
    let small = named("Hill Giant");
    let _rules = fixture_rules::activate(&[
        (knight, &TWO_SMALL_BLOCKS),
        (large, &LARGE_TRAMPLER),
        (small, &TRAMPLE_ATTACKER),
    ]);
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let first = spawn(&mut game, attacker, large, Zone::Battlefield);
    let future = spawn(&mut game, attacker, small, Zone::Battlefield);
    let a = spawn(&mut game, defender, knight, Zone::Battlefield);
    let b = spawn(&mut game, defender, knight, Zone::Battlefield);
    double_blocks(&mut game, [future, first], &[a, b]);
    let range = game.damage_assignment_range().unwrap();
    assert_eq!(range.source, game.object_ref(first));
    assert_eq!(range.target, Target::Card(a));
    act(
        &mut game,
        Action::AssignDamage {
            target: range.target,
            amount: 0,
        },
    );
    let range = game.damage_assignment_range().unwrap();
    assert_eq!(range.target, Target::Card(b));
    assert_eq!((range.minimum, range.maximum), (2, 7));
    reject(
        &mut game,
        Action::AssignDamage {
            target: range.target,
            amount: 1,
        },
    );
    act(
        &mut game,
        Action::AssignDamage {
            target: range.target,
            amount: 2,
        },
    );
    // The next two assignments, 3 and 1, exhaust the future source.
    assert_eq!(game.actor(), Some(defender));
    for _ in 0..2 {
        let defend = game.damage_assignment_range().unwrap();
        act(
            &mut game,
            Action::AssignDamage {
                target: defend.target,
                amount: 0,
            },
        );
    }
    assert_eq!(game.state.players[defender.index()].life, 15);
    assert_eq!(game.object_view(a).zone, Zone::Graveyard);
    assert_eq!(game.object_view(b).zone, Zone::Graveyard);
}

#[test]
fn forced_shared_trample_assignments_consume_linear_work() {
    const ONE_POWER: CardRules = CardRules {
        effect: Effect::Creature(1, 2),
        ..TRAMPLE_ATTACKER
    };
    const WALL: CardRules = CardRules {
        effect: Effect::Creature(0, 20),
        ..TWO_BLOCKS
    };
    let trampler = named("Hill Giant");
    let blocker = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(trampler, &ONE_POWER), (blocker, &WALL)]);
    let attacker = Player::P0;
    let defender = attacker.other();
    for pair_count in [32, 256] {
        let mut game = scenario(attacker);
        let defending = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
        let left = spawn(&mut game, attacker, trampler, Zone::Battlefield);
        let right = spawn(&mut game, attacker, trampler, Zone::Battlefield);
        let recipient = |card, lethal| DamageRecipient {
            card,
            lethal,
            minimum: 0,
        };
        // Leave one real choice at the end so the work count covers the owned
        // continuation rather than damage processing or subsequent effects.
        game.state.damage_choices.push(DamageChoice {
            source: game.damage_source(defending),
            defender: None,
            recipients: vec![recipient(left, 2), recipient(right, 2)].into(),
            next_recipient: 0,
            remaining: 2,
            reserved: 0,
            trample: false,
            tracks_other_damage: false,
            prior_blockers_lethal: true,
            as_unblocked_available: false,
        });
        for _ in 0..pair_count {
            let creature = spawn(&mut game, defender, blocker, Zone::Battlefield);
            for _ in 0..2 {
                let source = spawn(&mut game, attacker, trampler, Zone::Battlefield);
                game.state.damage_choices.push(DamageChoice {
                    source: game.damage_source(source),
                    defender: Some(CombatDefender::Player(defender)),
                    recipients: vec![recipient(creature, 20)].into(),
                    next_recipient: 0,
                    remaining: 1,
                    reserved: 0,
                    trample: true,
                    tracks_other_damage: true,
                    prior_blockers_lethal: true,
                    as_unblocked_available: false,
                });
            }
        }
        let meter = game.clone();
        Game::limit_next_legality_check(128 * pair_count);
        assert_eq!(meter.check_work(|| game.advance_damage_choices()), Some(()));
        assert_eq!(game.state.hits.len(), 2 * pair_count);
        assert_eq!(game.state.damage_choices.len(), 1);
        assert_eq!(game.actor(), Some(defender));
    }
}

#[test]
fn a_planeswalker_blocker_counts_forced_damage_from_an_unblocked_attacker() {
    const BASE: BaseStatSetter = BaseStatSetter {
        power: Some(1),
        toughness: Some(3),
        own_turn: false,
        condition: None,
    };
    const WALKER: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::SourceCounterCreature {
                    own_turn: false,
                    kind: CounterKind::Loyalty,
                    minimum: 1,
                    form: SourceCreatureForm::AddCreature,
                    subtypes: &[],
                    keywords: Keywords::NONE,
                },
                StaticAbilityFragment::BaseStatSetter(BASE),
            ],
        }],
        ..CardRules::EMPTY
    };
    let walker = named("Jace, Wielder of Mysteries");
    let trample = named("Hill Giant");
    let direct = named("Goblin Piker");
    let _rules = fixture_rules::activate(&[
        (walker, &WALKER),
        (trample, &TRAMPLE_ATTACKER),
        (direct, &ORDINARY_ATTACKER),
    ]);
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let blocker = spawn(&mut game, defender, walker, Zone::Battlefield);
    game.add_counter(blocker, CounterKind::Loyalty, 6);
    assert_eq!(game.stats(blocker).toughness, 3);
    let exact_walker = game.object_ref(blocker);
    let spill = spawn(&mut game, attacker, trample, Zone::Battlefield);
    let other = spawn(&mut game, attacker, direct, Zone::Battlefield);

    start_attack_declaration(&mut game);
    act(&mut game, Action::Attack { card: spill });
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: other,
            defender: exact_walker,
        },
    );
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: spill,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);

    let range = game.damage_assignment_range().unwrap();
    assert_eq!(range.target, Target::Card(blocker));
    assert_eq!((range.minimum, range.maximum), (0, 4));
    act(
        &mut game,
        Action::AssignDamage {
            target: range.target,
            amount: 0,
        },
    );
    assert_eq!(game.state.players[defender.index()].life, 16);
}

#[test]
fn many_blocks_meet_independent_requirements_and_assign_only_one_power_budget() {
    const UNLIMITED: CardRules = CardRules {
        effect: Effect::Creature(3, 10),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(None)],
        }],
        ..CardRules::EMPTY
    };
    let p = Player::P0;
    let q = Player::P1;
    let attacker = named("Hill Giant");
    let defender = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(attacker, &MUST_BE_BLOCKED), (defender, &UNLIMITED)]);
    let mut g = scenario(p);
    let attackers = [(); 4].map(|_| spawn(&mut g, p, attacker, Zone::Battlefield));
    let blocker = spawn(&mut g, q, defender, Zone::Battlefield);
    attack_all(&mut g, &attackers);
    for attacker in attackers {
        reject(&mut g, Action::FinishBlockers);
        let pair = Action::Block { blocker, attacker };
        act(&mut g, pair.clone());
        reject(&mut g, pair);
    }
    assert_eq!(g.observe(q).blocks.len(), 4);
    assert!(g.observe(p).blocks.is_empty());
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocking.as_slice(), [blocker]);
    pass_pair(&mut g);
    for (i, amount) in [1, 1, 0].into_iter().enumerate() {
        let range = g.damage_assignment_range().unwrap();
        assert_eq!(range.target, Target::Card(attackers[i]));
        assert_eq!(range.maximum, 3 - i as i128);
        act(
            &mut g,
            Action::AssignDamage {
                target: range.target,
                amount,
            },
        );
    }
    if let Some(last) = g.damage_assignment_range() {
        assert_eq!(last.target, Target::Card(attackers[3]));
        act(
            &mut g,
            Action::AssignDamage {
                target: last.target,
                amount: 1,
            },
        );
    }
    assert_eq!(g.object_view(blocker).damage, 8);
    for (id, damage) in attackers.into_iter().zip([1, 1, 0, 1]) {
        assert_eq!(g.object_view(id).damage, damage);
    }
}
#[test]
fn filling_three_menace_pairs_requires_two_distinct_defenders() {
    const MENACE: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        keywords: Keywords::MENACE,
        ..CardRules::EMPTY
    };
    const EXTRA: CardRules = CardRules {
        effect: Effect::Creature(2, 5),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(Some(2))],
        }],
        ..CardRules::EMPTY
    };
    let p = Player::P0;
    let q = Player::P1;
    let attacker = named("Hill Giant");
    let defender = named("Grizzly Bears");
    let _rules = fixture_rules::activate(&[(attacker, &MENACE), (defender, &EXTRA)]);
    let mut g = scenario(p);
    let attackers = [(); 3].map(|_| spawn(&mut g, p, attacker, Zone::Battlefield));
    let a = spawn(&mut g, q, defender, Zone::Battlefield);
    let mut alone = g.clone();
    attack_all(&mut alone, &attackers);
    reject(
        &mut alone,
        Action::Block {
            blocker: a,
            attacker: attackers[0],
        },
    );
    let b = spawn(&mut g, q, defender, Zone::Battlefield);
    attack_all(&mut g, &attackers);
    for blocker in [a, b] {
        for attacker in attackers {
            act(&mut g, Action::Block { blocker, attacker });
        }
        if blocker == a {
            reject(&mut g, Action::FinishBlockers);
        }
    }
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks.len(), 6);
}

#[test]
fn temporary_block_conditions_require_artifact_or_live_color_and_expire() {
    const REQUIRE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::RequireArtifactOrColorBlockersThisTurn {
                subject: Subject::Targets,
                color: ChoiceColor::Red,
            }],
        ),
        ..CardRules::EMPTY
    };
    let card = named("Giant Growth");
    let _rules = fixture_rules::activate(&[(card, &REQUIRE)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let a = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let legal = [
        put(&mut g, q, "Ornithopter", Zone::Battlefield),
        put(&mut g, q, "Goblin Piker", Zone::Battlefield),
    ];
    let b = put(&mut g, q, "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut g, p, card, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(a)));
    settle(&mut g);
    let mut expired = g.clone();
    expired.begin_step(Step::Cleanup);
    expired.finish_cleanup();
    assert!(expired.observe(p).blocker_keyword_requirements.is_empty());
    attack_all(&mut g, &[a]);
    reject(
        &mut g,
        Action::Block {
            blocker: b,
            attacker: a,
        },
    );
    for blocker in legal {
        act(
            &mut g,
            Action::Block {
                blocker,
                attacker: a,
            },
        );
    }
}

#[test]
fn a_lock_tied_to_your_untap_expires_even_under_different_control() {
    const LOCK: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[
                Instruction::Tap(Subject::Targets),
                Instruction::PreventUntapInYourNextStep(Subject::Targets),
            ],
        ),
        ..CardRules::EMPTY
    };
    let card = named("Giant Growth");
    let _rules = fixture_rules::activate(&[(card, &LOCK)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let a = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = spawn(&mut g, p, card, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(a)));
    settle(&mut g);
    assert!(g.object_view(a).tapped);
    let mut kept = g.clone();
    kept.untap_active_player();
    assert!(kept.object_view(a).tapped);
    kept.untap_active_player();
    assert!(!kept.object_view(a).tapped);
    g.state.objects[a as usize].controller = q;
    g.state.active = q;
    g.untap_active_player();
    assert!(!g.object_view(a).tapped);
    g.tap_objects_as(q, &[a]);
    g.state.active = p;
    g.untap_active_player();
    g.state.objects[a as usize].controller = p;
    g.untap_active_player();
    assert!(!g.object_view(a).tapped);
}

#[test]
fn a_global_opening_reveal_waits_for_the_first_upkeep_even_off_turn() {
    const GLOBAL_REVEALER: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::gain_life(6)],
        )],
        extras: &CardExtras {
            opening_hand_upkeep_trigger: Some(0),
            opening_hand_first_global_upkeep: true,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let revealer = named("Air Elemental");
    let _rules = fixture_rules::activate(&[(revealer, &GLOBAL_REVEALER)]);
    for starter in [Player::P0, Player::P1] {
        let holder = starter.other();
        let mut decks = [vec![Card::Forest; 12], vec![Card::Forest; 12]];
        decks[holder.index()] = vec![revealer; 12];
        let mut game = Game::new(Config {
            decks,
            seed: 20261230,
            starting_player: starter,
            deck_rules: DeckRules::Freeform,
        })
        .unwrap();
        act(&mut game, Action::Keep);
        act(&mut game, Action::Keep);
        if game.actor() == Some(starter) {
            act(&mut game, Action::FinishOpeningHand);
        }
        assert_eq!(game.actor(), Some(holder));
        let observation = game.observe(holder);
        let (index, object) = observation
            .actions
            .iter()
            .enumerate()
            .find_map(|(index, action)| match *action {
                Action::RevealOpeningHand { object } => Some((index, object)),
                _ => None,
            })
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(holder, observation.revision, index)
            .unwrap();
        act(&mut game, Action::RevealOpeningHand { object });
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(game.observe(starter).known_hand, [object]);
        assert_eq!(game.state.players[holder.index()].life, 20);
        act(&mut game, Action::FinishOpeningHand);
        assert_eq!(
            (game.state.active, game.state.step),
            (starter, Step::Upkeep)
        );
        let packet = game
            .state
            .stack
            .last()
            .expect("the game's first upkeep trigger");
        assert_eq!(packet.controller, holder);
        assert_eq!(packet.source_identity(), Some((object, revealer)));
        pass_pair(&mut game);
        assert_eq!(game.state.players[starter.index()].life, 20);
        assert_eq!(game.state.players[holder.index()].life, 26);
        assert_eq!(game.object_view(object.card).zone, Zone::Hand);
    }
}
