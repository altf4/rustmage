//! A targeted control batch remembers only actual changes of controller.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const CONTROL_BATCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            }),
            TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: usize::MAX,
            },
        ]),
        &[
            Instruction::GainControlRememberCount {
                subject: Subject::Targets,
                controller: PlayerSet::Targeted,
            },
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentTakesPermanent,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn give_away_two_permanents_together_and_draw_only_for_live_exact_gains() {
    let spell = Card::from_name("Opt").unwrap();
    let observer = Card::from_name("Interface Ace").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &CONTROL_BATCH), (observer, &OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let observer = spawn(&mut game, player, observer, Zone::Battlefield);
    let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let stale = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    announce(
        &mut game,
        spell,
        &[
            Target::Player(opponent),
            Target::Card(observer),
            Target::Card(equipment),
            Target::Card(stale),
        ],
    );

    let mut invalid_player = game.clone();
    invalid_player.state.players[opponent.index()].hexproof_until_end_turn = true;
    settle(&mut invalid_player);
    assert_eq!(invalid_player.object_view(observer).controller, player);
    assert_eq!(invalid_player.object_view(equipment).controller, player);
    assert_eq!(invalid_player.hand_count(player), 0);

    game.move_object(stale, Zone::Exile);
    game.move_object(stale, Zone::Battlefield);
    let new = game.object_ref(stale);
    act(&mut game, Action::Pass);
    let root = game.snapshot();
    let pass = game
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(opponent, game.revision(), pass)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&root).unwrap();
    assert_eq!(indexed.snapshot(), root);

    assert_eq!(game.object_view(observer).controller, opponent);
    assert_eq!(game.object_view(equipment).controller, opponent);
    assert_eq!(game.object_ref(stale), new);
    assert_eq!(game.object_view(stale).controller, player);
    assert_eq!(game.hand_count(player), 2);
    assert_eq!(game.state.pending, Pending::OrderTriggers { player });
    assert_eq!(game.state.ordering_triggers.len(), 2);
    assert!(
        game.state
            .ordering_triggers
            .iter()
            .all(|trigger| trigger.controller == player)
    );
}

#[test]
fn exact_activation_history_includes_mana_and_excludes_reentry() {
    const ACTIVATE: ActivatedAbility = ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        sorcery: false,
        once_per_turn: false,
    };
    const WALKER: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[
            ACTIVATE,
            ActivatedAbility {
                program: &[Instruction::AddMana(ManaProduction::Fixed([
                    0, 0, 0, 0, 0, 1,
                ]))],
                ..ACTIVATE
            },
        ],
        ..CardRules::EMPTY
    };
    let _fixtures = fixture_rules::activate(&[(
        Card::from_name("Ajani, Caller of the Pride").unwrap(),
        &WALKER,
    )]);
    let p = Player::P0;
    for use_mana_ability in [false, true] {
        let mut game = scenario(p);
        let walker = put(
            &mut game,
            p,
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 4);
        let original = game.object_ref(walker);
        assert!(!game.permanent_activated_this_turn(original));
        choose(&mut game, |action| match action {
            Action::ActivateMana {
                card, ability: 1, ..
            } => use_mana_ability && *card == walker,
            Action::Activate {
                card, ability: 0, ..
            } => !use_mana_ability && *card == walker,
            _ => false,
        });
        settle(&mut game);
        assert!(game.permanent_activated_this_turn(original));
        game.move_object(walker, Zone::Hand);
        game.move_object(walker, Zone::Battlefield);
        assert!(!game.permanent_activated_this_turn(game.object_ref(walker)));
    }
}

#[test]
fn target_checks_index_activation_and_block_histories_once_per_visit() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ids = (0..128)
        .map(|_| put(&mut g, p, "Grizzly Bears", Zone::Battlefield))
        .collect::<Vec<_>>();
    for &id in &ids[..64] {
        g.record_permanent_activation(g.object_ref(id));
    }
    let declared: Vec<_> = ids[32..96].iter().rev().copied().collect();
    g.record_declared_blockers(&declared);
    g.record_declared_blockers(&declared[..16]);
    for (i, &id) in ids.iter().enumerate() {
        assert_eq!(
            g.permanent_blocked_this_turn(g.object_ref(id)),
            (32..96).contains(&i)
        );
    }
    let check = |game: &Game, returned: bool| {
        Game::take_membership_work();
        assert!(game.choice_hint(|| {
            ids.iter().enumerate().all(|(i, &id)| {
                let object = game.object_ref(id);
                let same = !returned || i != 48;
                game.permanent_activated_this_turn(object) == (same && i < 64)
                    && game.permanent_blocked_this_turn(object) == (same && (32..96).contains(&i))
            })
        }));
        assert_eq!(Game::take_membership_work(), (128, 256));
    };
    check(&g, false);
    let mut branch = g.clone();
    branch.move_object(ids[48], Zone::Exile);
    branch.move_object(ids[48], Zone::Battlefield);
    check(&branch, true);
    check(&g, false);
}

#[test]
fn permanent_graveyard_turn_history_survives_moving_the_card_again() {
    let p = Player::P0;
    let mut game = scenario(p);
    let watcher = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    let exiled = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let discarded = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    let check = |game: &Game| {
        game.step_guard(
            StepGuard::PermanentPutIntoGraveyardThisTurn,
            p,
            game.object_ref(watcher),
            false,
        )
    };
    game.move_object(discarded, Zone::Graveyard);
    game.move_object(exiled, Zone::Exile);
    assert!(!check(&game));
    let before = game.snapshot();
    game.move_object(land, Zone::Graveyard);
    game.move_object(land, Zone::Exile);
    assert!(check(&game));
    game.restore(&before).unwrap();
    assert!(!check(&game));
}

#[test]
fn projected_permanent_graveyard_history_uses_the_replaced_destination() {
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let with_finality = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.add_counter(with_finality, CounterKind::Finality, 1);
    let incoming = put(&mut game, player, "Forest", Zone::Hand);
    let movement = game.entry_move(incoming, Zone::Battlefield, false);
    let world = FundingState::from_game(
        &game,
        &FundingGoal {
            actor: player,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        },
    );
    let guard = StepGuard::PermanentPutIntoGraveyardThisTurn;
    assert!(!world.entry_guard(guard, &movement));
    for (id, expected) in [(land, true), (with_finality, false)] {
        assert!(
            world.cost_departures(&[game.object_ref(id)], Zone::Graveyard, &mut |after| {
                assert_eq!(after.entry_guard(guard, &movement), expected);
                true
            })
        );
    }
    assert!(!world.entry_guard(guard, &movement));
}

#[test]
fn plus_one_counter_history_tracks_the_recipient_controller_and_entry() {
    const ENTERS_WITH_COUNTER: CardRules = CardRules {
        effect: Effect::Permanent,
        enters: InitialCounters {
            plus_one: 1,
            ..CardRules::EMPTY.enters
        },
        ..CardRules::EMPTY
    };
    let _fixture =
        fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &ENTERS_WITH_COUNTER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let recipient = put(&mut game, p, "Short Bow", Zone::Battlefield);
    let check = |game: &Game, player| {
        game.step_guard(
            StepGuard::ReceivedPlusOneCounterOnPermanentThisTurn,
            player,
            game.object_ref(recipient),
            false,
        )
    };
    game.effect_counter_by(
        recipient,
        CounterKind::Lore,
        1,
        p.other(),
        replacements::ResumeMode::Program,
    );
    assert!(!check(&game, p));
    let initial = game.snapshot();
    game.effect_counter_by(
        recipient,
        CounterKind::PlusOne,
        1,
        p.other(),
        replacements::ResumeMode::Program,
    );
    game.move_object(recipient, Zone::Exile);
    assert!(check(&game, p));
    assert!(!check(&game, p.other()));
    game.restore(&initial).unwrap();
    let entrant = put(&mut game, p, "Short Bow", Zone::Hand);
    cast(&mut game, entrant, None);
    settle(&mut game);
    assert!(check(&game, p));
    assert!(!check(&game, p.other()));
}

#[test]
fn live_land_count_rechecks_a_creatures_power_at_resolution() {
    const DESTROY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::PowerAtMostStat(StatValue::CONTROLLER_LANDS),
            })),
            &[Instruction::Destroy],
        ),
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &DESTROY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    let candidate = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let first = put(&mut game, p, "Forest", Zone::Battlefield);
    reject(&mut game, Action::AnnounceCast { card: spell });
    let _second = put(&mut game, p, "Forest", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(candidate)));

    let mut shrunk = game.clone();
    shrunk.move_object(first, Zone::Hand);
    settle(&mut shrunk);
    assert_eq!(shrunk.object_view(candidate).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(candidate).zone, Zone::Graveyard);
}

#[test]
fn revealing_a_land_or_double_faced_card_uses_the_actual_draw_event() {
    const DRAW_IF: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::RevealTopDrawIf(LibrarySelectionFilter::AnyOf(
                &[
                    LibrarySelectionFilter::Kinds(2),
                    LibrarySelectionFilter::DoubleFaced,
                ],
            ))],
        ),
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &DRAW_IF)]);
    let p = Player::P0;
    for (name, drawn) in [
        ("Forest", true),
        ("Brigid, Clachan's Heart", true),
        ("Shock", false),
    ] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, "Opt", Zone::Hand);
        let top = put(&mut game, p, name, Zone::Library);
        cast(&mut game, spell, None);
        settle(&mut game);
        let reveal = game.observe(p.other()).last_library_reveal.unwrap();
        assert_eq!(reveal.revealed.object, RevealedLibraryCard::FACE_ONLY);
        assert_eq!(reveal.revealed.card, game.object_view(top).card);
        assert_eq!(reveal.drawn, drawn.then(|| game.object_ref(top)));
        assert_eq!(
            game.state.players[p.index()].cards_drawn_this_turn,
            u64::from(drawn)
        );
        assert_eq!(
            game.object_view(top).zone,
            if drawn { Zone::Hand } else { Zone::Library }
        );
    }
}

#[test]
fn reflexive_target_limit_uses_the_actual_tap_count() {
    const TAP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::TapAnyUntappedPermanents,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        kinds: 1,
                        keywords: Keywords::NONE,
                        source_only: false,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 0,
                    optional_skip: None,
                },
                Instruction::ReflexiveWithTargetLimit {
                    ability: 0,
                    limit: AmountValue::MovedCount,
                },
            ],
        ),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueAtMost {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 0,
                    relation: 1,
                    other: false,
                    nonland: true,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                amount: AmountValue::ReflexiveTargetLimit,
                maximum: None,
            })),
            program: &[Instruction::ShuffleTargetIntoLibrary],
        }],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &TAP)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let expensive = put(&mut game, p.other(), "Doubling Season", Zone::Battlefield);
    let eligible = put(&mut game, p.other(), "Short Bow", Zone::Battlefield);
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut one = game.clone();
    for card in [first, second] {
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseEffectObject { object });
    }
    let object = one.object_ref(first);
    act(&mut one, Action::ChooseEffectObject { object });
    act(&mut one, Action::FinishEffectChoice);
    settle(&mut one);
    assert_eq!(one.object_view(eligible).zone, Zone::Battlefield);

    act(&mut game, Action::FinishEffectChoice);
    if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(expensive),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(eligible),
        },
    );
    settle(&mut game);
    assert!(game.object_view(first).tapped && game.object_view(second).tapped);
    assert_eq!(game.object_view(eligible).zone, Zone::Library);
}

#[test]
fn sampled_attacking_token_uses_the_current_other_attackers() {
    const SAMPLE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AttackDeclared {
                minimum: 1,
                power_min: None,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateSizedAttackingToken {
                token: Card::from_catalogue_id(5329),
                size: ResolvedStatValue::GreatestOtherAttackingCreaturePower,
            }],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SAMPLE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [source, other] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    assert_eq!(
        game.stat_value(
            StatValue::OtherAttackingCreatureCount,
            game.object_ref(source),
            p,
        ),
        1
    );
    let mut shrunk = game.clone();
    shrunk.move_object(other, Zone::Graveyard);
    for candidate in [&mut game, &mut shrunk] {
        act(candidate, Action::Pass);
        act(candidate, Action::Pass);
        if matches!(candidate.state.pending, Pending::Mobilize { .. }) {
            act(
                candidate,
                Action::ChooseMobilizeDefender {
                    defender: CombatDefender::Player(p.other()),
                },
            );
        }
        settle(candidate);
    }
    let token = game
        .controlled_token_ids(p)
        .next()
        .expect("attacking token");
    assert_eq!(stats(&game, token), (3, 3));
    assert!(game.object_view(token).tapped && game.object_view(token).attacking);
    assert!(shrunk.controlled_token_ids(p).next().is_none());
}
