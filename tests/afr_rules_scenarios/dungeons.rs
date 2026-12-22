//! Small dungeon graphs isolate CR 309/701.49 timing from the AFR room effects.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FORK: Card = Card::Island;
const ONE_ROOM: Card = Card::Mountain;

const fn room(targets: TargetPlan, program: &'static [Instruction]) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::DungeonRoom,
        targets,
        program,
    }
}

const FORK_RULES: CardRules = CardRules {
    effect: Effect::Dungeon,
    extras: &CardExtras {
        dungeon_rooms: &[
            DungeonRoom {
                name: "Entry",
                exits: &[1, 2],
            },
            DungeonRoom {
                name: "Well",
                exits: &[],
            },
            DungeonRoom {
                name: "Shrine",
                exits: &[],
            },
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[
        room(
            TargetPlan::NONE,
            &[Instruction::GainLife(PlayerSet::Controller, 1)],
        ),
        room(
            TargetPlan::NONE,
            &[Instruction::Draw(PlayerSet::Controller, 1)],
        ),
        room(
            TargetPlan::NONE,
            &[Instruction::GainLife(PlayerSet::Controller, 2)],
        ),
    ],
    ..CardRules::EMPTY
};
const SINGLE_RULES: CardRules = CardRules {
    effect: Effect::Dungeon,
    extras: &CardExtras {
        dungeon_rooms: &[DungeonRoom {
            name: "Door",
            exits: &[],
        }],
        ..CardExtras::EMPTY
    },
    triggers: &[room(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::Tap],
    )],
    ..CardRules::EMPTY
};
const SOURCES: &[Card] = &[FORK, ONE_ROOM];
const VENTURE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        cost: ActivationCost::ZERO,
        sorcery: false,
        once_per_turn: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::VentureIntoDungeon(SOURCES)],
    }],
    ..CardRules::EMPTY
};
const DOUBLER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalOwnedDungeonRoomTrigger],
    }],
    ..CardRules::EMPTY
};
const LIMIT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentsVentureOncePerTurn],
    }],
    ..CardRules::EMPTY
};
const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DungeonCompleted,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
    }],
    ..CardRules::EMPTY
};
const DUNGEON_RULES: &[(Card, &CardRules)] = &[
    (FORK, &FORK_RULES),
    (ONE_ROOM, &SINGLE_RULES),
    (Card::GrizzlyBears, &VENTURE),
    (Card::Plains, &DOUBLER),
    (Card::Swamp, &LIMIT),
    (Card::GoblinPiker, &WATCHER),
];

#[test]
fn a_complete_dungeon_is_a_command_card_excluded_from_decks_and_sideboards() {
    const CHECKED: Effect = FORK_RULES.checked_effect();
    assert_eq!(CHECKED, Effect::Dungeon);
    let _rules = fixture_rules::activate(DUNGEON_RULES);
    assert!(FORK.is_dungeon());
    let base = Config {
        decks: [vec![Card::Forest; 60], vec![Card::Forest; 60]],
        seed: 1,
        starting_player: Player::P0,
        deck_rules: DeckRules::Constructed,
    };
    let mut main_deck = base.clone();
    main_deck.decks[1][0] = FORK;
    assert!(
        matches!(Game::new(main_deck), Err(Error::InvalidDeck(message))
        if message == "dungeons cannot be submitted in decks")
    );
    let sideboard = OutsideGameConfig {
        mode: OutsideGameMode::ConstructedSideboard,
        pools: [vec![FORK], vec![]],
    };
    assert!(
        matches!(Game::new_with_outside(base, sideboard), Err(Error::InvalidDeck(message))
        if message == "outside-game pool requires supported physical front cards")
    );
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn venture(game: &mut Game, source: CardId) {
    choose(
        game,
        |action| matches!(action, Action::Activate { card, ability: 0, .. } if *card == source),
    );
    pass_pair(game);
}
fn stack_waiting_triggers(game: &mut Game) {
    for _ in 0..12 {
        if game.state.pending == Pending::Priority {
            return;
        }
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    panic!("fixture trigger announcement exceeded bound")
}
fn history(game: &Game, player: Player) -> DungeonPlayerView {
    game.observe(player).dungeons.unwrap()[player.index()].clone()
}

#[test]
fn venture_choices_branch_with_owned_room_and_source_after_parent_disposal() {
    let _rules = fixture_rules::activate(DUNGEON_RULES);
    let p = Player::P1;
    let mut root = scenario(p);
    let source = spawn(&mut root, p, Card::GrizzlyBears, Zone::Battlefield);
    venture(&mut root, source);
    assert_eq!(
        root.observe(p).dungeon_choice,
        Some(DungeonChoiceView::Dungeon { choices: SOURCES })
    );
    assert!(root.observe(p.other()).dungeon_choice.is_none());
    reject(
        &mut root,
        Action::ChooseDungeon {
            dungeon: Card::Forest,
        },
    );
    reject(&mut root, Action::ChooseDungeonRoom { room: 1 });
    let checkpoint = root.snapshot();
    let mut raw = root.clone();
    let mut indexed = root.clone();
    let mut other = root.clone();
    let enter = Action::ChooseDungeon { dungeon: FORK };
    let at = root
        .legal_actions()
        .iter()
        .position(|a| *a == enter)
        .unwrap();
    drop(root);
    act(&mut raw, enter);
    indexed.apply_index(p, indexed.revision(), at).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    let entry = history(&raw, p).current.unwrap();
    assert_eq!(
        (entry.dungeon, entry.room, entry.room_name),
        (FORK, 0, "Entry")
    );
    assert_eq!(raw.object_view(entry.object.card).zone, Zone::Command);
    assert_eq!(raw.observe(p).dungeons, raw.observe(p.other()).dungeons);
    pass_pair(&mut raw);
    assert_eq!(raw.state.players[p.index()].life, 21);
    venture(&mut raw, source);
    assert_eq!(
        raw.observe(p).dungeon_choice,
        Some(DungeonChoiceView::Room {
            choices: vec![(1, "Well"), (2, "Shrine")]
        })
    );
    reject(&mut raw, Action::ChooseDungeonRoom { room: 0 });
    let fork = raw.snapshot();
    let mut well = raw.clone();
    act(&mut well, Action::ChooseDungeonRoom { room: 1 });
    let hand = well.state.players[p.index()].cards_drawn_this_turn;
    pass_pair(&mut well);
    assert_eq!(
        well.state.players[p.index()].cards_drawn_this_turn,
        hand + 1
    );
    assert_eq!(history(&well, p).completed, vec![(FORK, 1)]);
    well.restore(&fork).unwrap();
    act(&mut well, Action::ChooseDungeonRoom { room: 2 });
    pass_pair(&mut well);
    assert_eq!(well.state.players[p.index()].life, 23);
    assert_eq!(history(&well, p).completed, vec![(FORK, 1)]);
    other.restore(&checkpoint).unwrap();
    act(&mut other, Action::ChooseDungeon { dungeon: ONE_ROOM });
    act(
        &mut other,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    assert_eq!(history(&other, p).current.unwrap().dungeon, ONE_ROOM);
    other.move_object(source, Zone::Graveyard);
    pass_pair(&mut other);
    assert_eq!(history(&other, p).completed, vec![(ONE_ROOM, 1)]);
    assert_eq!(history(&well, p.other()).completed, vec![]);
}

#[test]
fn bottom_room_waits_for_earlier_and_extra_triggers_but_another_venture_completes_it_now() {
    let _rules = fixture_rules::activate(DUNGEON_RULES);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    spawn(&mut game, p, Card::Plains, Zone::Battlefield);
    spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    venture(&mut game, source);
    act(&mut game, Action::ChooseDungeon { dungeon: FORK });
    stack_waiting_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    let original = history(&game, p).current.unwrap().object;
    venture(&mut game, source);
    act(&mut game, Action::ChooseDungeonRoom { room: 2 });
    stack_waiting_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 4);
    pass_pair(&mut game);
    pass_pair(&mut game);
    // The two final room abilities resolved, but the two opening room
    // abilities are still on the stack from this same dungeon.
    assert_eq!(game.state.players[p.index()].life, 24);
    assert!(history(&game, p).completed.is_empty());
    let mut forced = game.clone();
    venture(&mut forced, source);
    assert_eq!(history(&forced, p).completed, vec![(FORK, 1)]);
    act(&mut forced, Action::ChooseDungeon { dungeon: FORK });
    stack_waiting_triggers(&mut forced);
    let fresh = history(&forced, p).current.unwrap();
    assert_ne!(fresh.object, original);
    assert_eq!(fresh.room, 0);
    while !forced.state.stack.is_empty() {
        pass_pair(&mut forced);
    }
    assert_eq!(forced.state.players[p.index()].life, 32);
    assert_eq!(history(&forced, p).current.unwrap(), fresh);
    pass_pair(&mut game);
    assert!(history(&game, p).completed.is_empty());
    pass_pair(&mut game);
    assert_eq!(history(&game, p).completed, vec![(FORK, 1)]);
    assert!(history(&game, p).current.is_none());
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.index()].life, 30);
}

#[test]
fn late_venture_restriction_counts_actual_ventures_per_player_per_turn() {
    let _rules = fixture_rules::activate(DUNGEON_RULES);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let enemy = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    venture(&mut g, source);
    act(&mut g, Action::ChooseDungeon { dungeon: FORK });
    pass_pair(&mut g);
    spawn(&mut g, p.other(), Card::Swamp, Zone::Battlefield);
    venture(&mut g, source);
    assert_eq!(g.state.pending, Pending::Priority);
    assert!(g.state.stack.is_empty());
    assert_eq!(history(&g, p).current.unwrap().room, 0);
    act(&mut g, Action::Pass);
    venture(&mut g, enemy);
    act(&mut g, Action::ChooseDungeon { dungeon: ONE_ROOM });
    assert_eq!(g.state.pending, Pending::Targets { player: p.other() });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    assert_eq!(g.state.pending, Pending::Priority);
    assert_eq!(
        g.state.stack.len(),
        1,
        "the venture limiter does not double rooms"
    );
    pass_pair(&mut g);
    assert!(g.object_view(source).tapped);
    assert_eq!(history(&g, p.other()).completed, vec![(ONE_ROOM, 1)]);
    g.finish_cleanup();
    // Even on the opponent's turn this is the first venture in its new turn.
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    venture(&mut g, source);
    act(&mut g, Action::ChooseDungeonRoom { room: 2 });
    pass_pair(&mut g);
    assert_eq!(history(&g, p).completed, vec![(FORK, 1)]);
}

mod room_effects {
    use super::*;

    const fn chamber(triggers: &'static [TriggeredAbility]) -> CardRules {
        CardRules {
            effect: Effect::Dungeon,
            extras: &CardExtras {
                dungeon_rooms: &[DungeonRoom {
                    name: "Chamber",
                    exits: &[],
                }],
                ..CardExtras::EMPTY
            },
            triggers,
            ..CardRules::EMPTY
        }
    }
    const EXILE_PLAY: CardRules = chamber(&[room(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(2),
            },
            Instruction::PlayRememberedExilePaid,
        ],
    )]);
    const DRAW_CAST: CardRules = chamber(&[room(
        TargetPlan::NONE,
        &[
            Instruction::DrawRememberedObjects(3),
            Instruction::RevealRememberedHandMayCastOneFree,
        ],
    )]);
    const ATTACK_LOCK: CardRules = chamber(&[room(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::PreventTargetAttackUntilNextTurn],
    )]);
    const ARTIFACT_CREATURE_LAND: SacrificeFilter = SacrificeFilter {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 16 | 1 | 2,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
    };
    const GROUP_SACRIFICE: CardRules = chamber(&[room(
        TargetPlan::NONE,
        &[
            Instruction::Discard(PlayerSet::Controller, 1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeDistinctCardTypes(16 | 1 | 2),
                amount: 3,
                players: PlayerSet::Controller,
                filter: ARTIFACT_CREATURE_LAND,
                optional_skip: None,
            },
        ],
    )]);
    const OPTIONAL_SACRIFICE: CardRules = chamber(&[room(
        TargetPlan::NONE,
        &[Instruction::MaySacrificeOrLoseLife {
            players: PlayerSet::Each,
            filter: ARTIFACT_CREATURE_LAND,
            life: 2,
        }],
    )]);
    const OPTIONAL_DISCARD: CardRules = chamber(&[room(
        TargetPlan::NONE,
        &[Instruction::MayDiscardOrLoseLife {
            players: PlayerSet::Each,
            amount: 2,
        }],
    )]);
    const DOUBLE_DRAW: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::DoubleDraw],
        }],
        ..CardRules::EMPTY
    };
    const NO_SACRIFICES: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledPermanentsCannotBeSacrificed],
        }],
        ..CardRules::EMPTY
    };

    fn fixtures(chamber: &'static CardRules) -> fixture_rules::Guard {
        fixture_rules::activate(&[
            (ONE_ROOM, chamber),
            (FORK, &FORK_RULES),
            (Card::GrizzlyBears, &VENTURE),
            (Card::Swamp, &DOUBLE_DRAW),
            (
                Card::from_name("Anthem of Champions").unwrap(),
                &NO_SACRIFICES,
            ),
        ])
    }

    fn enter_chamber(game: &mut Game, player: Player) -> CardId {
        let source = spawn(game, player, Card::GrizzlyBears, Zone::Battlefield);
        if game.actor() != Some(player) {
            act(game, Action::Pass);
        }
        venture(game, source);
        act(game, Action::ChooseDungeon { dungeon: ONE_ROOM });
        source
    }

    #[test]
    fn play_exact_exiles_immediately_in_either_order_with_paid_cast_and_land_allowance() {
        let fixtures = fixtures(&EXILE_PLAY);
        let p = Player::P1;
        let mut root = scenario(p);
        fixtures.pair_faces(Card::Divination, Card::Plains);
        let old = spawn(&mut root, p, Card::GoblinPiker, Zone::Exile);
        let modal = spawn(&mut root, p, Card::Divination, Zone::Library);
        let spell = spawn(&mut root, p, Card::GoblinPiker, Zone::Library);
        enter_chamber(&mut root, p);
        pass_pair(&mut root);
        let cast_action = |game: &Game, id| Action::CastExiledDuringResolution {
            object: game.object_ref(id),
            face: CastFace::Normal,
        };
        let back = Action::PlayResolutionLandBack {
            object: root.object_ref(modal),
        };
        let cast_spell = cast_action(&root, spell);
        let outside = cast_action(&root, old);
        reject(&mut root, outside);
        assert!(root.legal_actions().contains(&back));
        let view = root.observe(p.other()).resolution_free_casts.unwrap();
        assert!(
            view.remaining.contains(&root.object_ref(spell))
                && view.remaining.contains(&root.object_ref(modal))
        );
        let start = root.snapshot();
        let mut indexed = root.clone();
        let i = root
            .legal_actions()
            .iter()
            .position(|a| a == &back)
            .unwrap();
        indexed.apply_index(p, indexed.revision(), i).unwrap();
        let mut raw = root.clone();
        drop(root);
        act(&mut raw, back.clone());
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert!(raw.state.land_played);
        assert_eq!(raw.object_view(modal).card, Card::Plains);
        assert_eq!(raw.object_view(modal).zone, Zone::Battlefield);
        act(&mut raw, cast_spell.clone());
        pay(&mut raw);
        let cost = raw.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(cost.method, CastMethod::Normal);
        assert_eq!(cost.payment.iter().sum::<u32>(), 2);
        act(&mut raw, Action::FinishResolutionCasts);
        settle(&mut raw);
        assert_eq!(raw.object_view(spell).zone, Zone::Battlefield);
        assert_eq!(history(&raw, p).completed, [(ONE_ROOM, 1)]);

        indexed.restore(&start).unwrap();
        act(&mut indexed, cast_spell.clone());
        pay(&mut indexed);
        assert!(indexed.legal_actions().contains(&back));
        act(&mut indexed, Action::FinishResolutionCasts);
        assert_eq!(indexed.object_view(modal).zone, Zone::Exile);
        reject(&mut indexed, back.clone());
        indexed.restore(&start).unwrap();
        indexed.state.land_played = true;
        reject(&mut indexed, back.clone());
        indexed.state.land_played = false;
        indexed.state.active = p.other();
        reject(&mut indexed, back);
        indexed.state.players[p.index()].mana = [0; 6];
        reject(&mut indexed, cast_spell);
    }

    #[test]
    fn free_cast_room_reveals_only_actual_draws_with_doubling_and_draw_replacement() {
        let _rules = fixtures(&DRAW_CAST);
        let p = Player::P0;
        let mut game = scenario(p);
        spawn(&mut game, p, Card::Swamp, Zone::Battlefield);
        let old = spawn(&mut game, p, Card::GoblinPiker, Zone::Hand);
        let hits: Vec<_> = (0..6)
            .map(|_| spawn(&mut game, p, Card::GoblinPiker, Zone::Library))
            .collect();
        enter_chamber(&mut game, p);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(
            game.state.stack.len(),
            1,
            "a draw doubler does not double rooms"
        );
        let before = game.snapshot();
        pass_pair(&mut game);
        assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 6);
        assert_eq!(
            game.observe(p)
                .resolution_free_casts
                .unwrap()
                .remaining
                .len(),
            6
        );
        let revealed = &game.observe(p.other()).known_hand;
        assert!(!revealed.contains(&game.object_ref(old)));
        for &hit in &hits {
            assert!(revealed.contains(&game.object_ref(hit)));
        }
        let cast_card = |game: &Game, card| Action::CastFreeDuringResolution {
            object: game.object_ref(card),
            face: CastFace::Normal,
        };
        let unrelated = cast_card(&game, old);
        reject(&mut game, unrelated);
        let offer = game.snapshot();
        game.state.players[p.index()].mana = [0; 6];
        let first = cast_card(&game, hits[0]);
        let second = cast_card(&game, hits[1]);
        act(&mut game, first);
        pay(&mut game);
        assert_eq!(
            game.state.stack.last().unwrap().cast.unwrap().payment,
            [0; 6]
        );
        reject(&mut game, second);
        act(&mut game, Action::FinishResolutionCasts);
        settle(&mut game);
        assert_eq!(game.object_view(hits[0]).zone, Zone::Battlefield);
        game.restore(&offer).unwrap();
        act(&mut game, Action::FinishResolutionCasts);
        assert!(
            hits.iter()
                .all(|&id| game.object_view(id).zone == Zone::Hand)
        );
        game.restore(&before).unwrap();
        let source = game.state.stack.last().unwrap().source.unwrap().object;
        // An independent next-draw replacement changes one draw into exile.
        // With a doubler present the affected player chooses which applies first.
        game.replace_next_draw_with_top_exile_play(p, source);
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::MiracleReveal { player: p });
        choose(&mut game, |a| {
            matches!(a, Action::ChooseDrawExileReplacement { .. })
        });
        assert_eq!(game.object_view(hits[5]).zone, Zone::Exile);
        assert!(
            !game
                .observe(p.other())
                .known_hand
                .contains(&game.object_ref(hits[5]))
        );
        assert_eq!(
            game.observe(p)
                .resolution_free_casts
                .unwrap()
                .remaining
                .len(),
            4
        );
    }

    #[test]
    fn stored_attack_restriction_allows_blocking_and_ends_on_the_resolving_players_turn() {
        let _rules = fixtures(&ATTACK_LOCK);
        let p = Player::P1;
        let mut game = scenario(p);
        let target = spawn(&mut game, p.other(), Card::GoblinPiker, Zone::Battlefield);
        let attacker = enter_chamber(&mut game, p);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        pass_pair(&mut game);
        assert_eq!(history(&game, p).completed, [(ONE_ROOM, 1)]);
        assert!(game.combat_restricted(target, true));
        assert!(!game.combat_restricted(target, false));
        let saved = game.snapshot();
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);
        act(
            &mut game,
            Action::Block {
                blocker: target,
                attacker,
            },
        );
        game.restore(&saved).unwrap();
        game.finish_cleanup();
        assert_eq!(game.state.active, p.other());
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        reject(&mut game, Action::Attack { card: target });
        game.finish_cleanup();
        assert_eq!(game.state.active, p);
        assert!(!game.combat_restricted(target, true));
        game.restore(&saved).unwrap();
        game.move_object(target, Zone::Hand);
        game.move_object(target, Zone::Battlefield);
        assert!(!game.combat_restricted(target, true));
    }

    #[test]
    fn optional_sacrifices_choose_in_apnap_order_then_commit_life_loss_or_both_costs() {
        let _rules = fixtures(&OPTIONAL_SACRIFICE);
        let active = Player::P1;
        let owner = active.other();
        let mut game = scenario(active);
        let first = spawn(&mut game, active, Card::Forest, Zone::Battlefield);
        let second = spawn(&mut game, owner, Card::Plains, Zone::Battlefield);
        enter_chamber(&mut game, owner);
        pass_pair(&mut game);
        let before = game.snapshot();
        let pay_first = Action::Sacrifice {
            object: game.object_ref(first),
        };
        let pay_second = Action::Sacrifice {
            object: game.object_ref(second),
        };
        assert_eq!(game.actor(), Some(active));
        reject(&mut game, pay_second.clone());
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &pay_first)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(active, indexed.revision(), index)
            .unwrap();
        act(&mut game, pay_first.clone());
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(game.object_view(first).zone, Zone::Battlefield);
        assert_eq!(game.actor(), Some(owner));
        assert_eq!(
            game.observe(owner).effect_choice.unwrap().selected[active.index()],
            [game.object_ref(first)]
        );
        act(&mut game, Action::DeclineEffectPayment);
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(game.object_view(second).zone, Zone::Battlefield);
        assert_eq!(game.state.players[owner.index()].life, 18);
        act(&mut indexed, pay_second);
        assert_eq!(indexed.object_view(first).zone, Zone::Graveyard);
        assert_eq!(indexed.object_view(second).zone, Zone::Graveyard);
        assert!(indexed.state.players.iter().all(|player| player.life == 20));
        game.restore(&before).unwrap();
        act(&mut game, Action::DeclineEffectPayment);
        act(&mut game, Action::DeclineEffectPayment);
        assert!(game.state.players.iter().all(|player| player.life == 18));
        let mut locked = scenario(active);
        spawn(&mut locked, active, Card::Forest, Zone::Battlefield);
        spawn(
            &mut locked,
            active,
            Card::from_name("Anthem of Champions").unwrap(),
            Zone::Battlefield,
        );
        enter_chamber(&mut locked, owner);
        pass_pair(&mut locked);
        assert_eq!(locked.actor(), Some(owner));
        act(&mut locked, Action::DeclineEffectPayment);
        assert_eq!(locked.state.players[active.index()].life, 18);
    }

    #[test]
    fn type_slots_reassign_a_full_chain_without_reusing_a_card() {
        use rustmage_core::engine::card_type_assignment::{
            distinct_type_assignment, maximum_distinct_type_count,
        };
        let mut masks = (0..15).map(|shift| 3u16 << shift).collect::<Vec<_>>();
        masks.push(1);
        assert!(distinct_type_assignment(&masks));
        assert_eq!(maximum_distinct_type_count(&masks), 16);
        // Sixteen nonempty rows but one fewer reachable slot.
        masks[14] = 1 << 14;
        assert!(!distinct_type_assignment(&masks));
        masks.extend([1u16; 4096]);
        assert_eq!(maximum_distinct_type_count(&masks), 15);
        masks.push(1 << 15);
        assert_eq!(maximum_distinct_type_count(&masks), 16);
    }

    #[test]
    fn mandatory_sacrifices_assign_different_types_to_the_maximum_possible_group() {
        let _rules = fixtures(&GROUP_SACRIFICE);
        let p = Player::P0;
        let mut game = scenario(p);
        let hand = spawn(&mut game, p, Card::Forest, Zone::Hand);
        let artifact = put(&mut game, p, "Network Terminal", Zone::Battlefield);
        let mixed = spawn(
            &mut game,
            p,
            Card::from_name("Walking Skyscraper").unwrap(),
            Zone::Battlefield,
        );
        let land = spawn(&mut game, p, Card::Plains, Zone::Battlefield);
        let another_land = spawn(&mut game, p, Card::Plains, Zone::Battlefield);
        let enemy = spawn(&mut game, p.other(), Card::Forest, Zone::Battlefield);
        let source = enter_chamber(&mut game, p);
        pass_pair(&mut game);
        act(&mut game, Action::Discard { card: hand });
        assert_eq!(game.object_view(hand).zone, Zone::Graveyard);
        let sacrifice = |g: &Game, id| Action::Sacrifice {
            object: g.object_ref(id),
        };
        let other_player = sacrifice(&game, enemy);
        reject(&mut game, other_player);
        let saved = game.snapshot();
        assert_eq!(
            game.observe(p).effect_choice.unwrap().required[p.index()],
            3
        );
        let pick = sacrifice(&game, mixed);
        act(&mut game, pick);
        let pick = sacrifice(&game, artifact);
        act(&mut game, pick);
        let duplicate = sacrifice(&game, mixed);
        reject(&mut game, duplicate);
        let impossible = sacrifice(&game, source);
        reject(&mut game, impossible);
        assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
        let pick = sacrifice(&game, land);
        act(&mut game, pick);
        for id in [artifact, mixed, land] {
            assert_eq!(game.object_view(id).zone, Zone::Graveyard);
        }
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
        game.restore(&saved).unwrap();
        let first = sacrifice(&game, land);
        let second = sacrifice(&game, another_land);
        act(&mut game, first);
        reject(&mut game, second);
        // A separate battlefield with five candidates but only two fillable types.
        let mut partial = scenario(p);
        for _ in 0..4 {
            spawn(&mut partial, p, Card::Plains, Zone::Battlefield);
        }
        enter_chamber(&mut partial, p);
        pass_pair(&mut partial);
        assert_eq!(
            partial.observe(p).effect_choice.unwrap().required[p.index()],
            2
        );
        choose(&mut partial, |a| matches!(a, Action::Sacrifice { .. }));
        choose(&mut partial, |a| matches!(a, Action::Sacrifice { .. }));
        assert_eq!(history(&partial, p).completed, [(ONE_ROOM, 1)]);
    }

    #[test]
    fn optional_discard_room_keeps_the_first_identity_private_until_both_players_decide() {
        let _rules = fixtures(&OPTIONAL_DISCARD);
        let p = Player::P1;
        let mut game = scenario(p);
        let first = spawn(&mut game, p, Card::GoblinPiker, Zone::Hand);
        spawn(&mut game, p.other(), Card::Forest, Zone::Hand);
        enter_chamber(&mut game, p.other());
        pass_pair(&mut game);
        act(&mut game, Action::Discard { card: first });
        let view = game.observe(p.other());
        assert!(view.effect_discards.is_empty());
        assert!(!view.objects.iter().any(|o| o.id == first));
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        act(&mut game, Action::ChooseOptional { accept: false });
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(game.state.players[p.other().index()].life, 18);
    }
}
