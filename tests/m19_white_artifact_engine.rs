//! Shared white and artifact rules exercised through owned games.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const EXILE_PREFIX: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[Instruction::ExileTargetLibraryUntilInstantSorceryCastAndBottom],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn activate_exile_prefix(game: &mut Game, player: Player, wand: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: wand,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    pay(game);
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn opponent_exile_prefix_can_cast_the_exact_hit_or_return_it_with_the_rest() {
    let artifact = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &EXILE_PREFIX)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let own_library = game.state.players[player.index()].library.clone();
        let wand = spawn(&mut game, player, artifact, Zone::Battlefield);
        let deeper_spell = put(&mut game, opponent, "Shock", Zone::Library);
        let hit = put(&mut game, opponent, "Opt", Zone::Library);
        let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Library);
        let land = put(&mut game, opponent, "Island", Zone::Library);
        activate_exile_prefix(&mut game, player, wand);
        resolve_top(&mut game);

        assert_eq!(game.actor(), Some(player));
        for viewer in [Player::P0, Player::P1] {
            let view = game.observe(viewer);
            for id in [hit, creature, land] {
                assert!(view.objects.iter().any(|object| {
                    object.id == id && object.zone == Zone::Exile && object.owner == opponent
                }));
            }
            assert!(!view.objects.iter().any(|object| object.id == deeper_spell));
        }
        let offer = Action::CastExiledDuringResolution {
            object: game.object_ref(hit),
            face: CastFace::Normal,
        };
        assert!(game.legal_actions().contains(&offer));

        let before = game.snapshot();
        let revision = game.revision();
        let decline = Action::FinishResolutionCasts;
        let decline_index = game
            .legal_actions()
            .iter()
            .position(|a| *a == decline)
            .unwrap();
        let mut raw = game.clone();
        let mut indexed = game.clone();
        act(&mut raw, decline);
        indexed
            .apply_index(player, revision, decline_index)
            .unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(game.snapshot(), before);
        let bottom = &raw.state.players[opponent.index()].library[..3];
        assert!([hit, creature, land].iter().all(|id| bottom.contains(id)));
        assert_eq!(raw.top_library_card(opponent), Some(deeper_spell));
        assert_eq!(raw.state.players[player.index()].library, own_library);

        act(&mut game, offer);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
            act(&mut game, Action::FinishResolutionCasts);
        }
        assert_eq!(game.object_view(hit).zone, Zone::Stack);
        let packet = game.state.stack.last().unwrap();
        assert_eq!(packet.controller, player);
        assert_eq!(packet.cast.unwrap().payment, [0; 6]);
        let bottom = &game.state.players[opponent.index()].library[..2];
        assert!(bottom.contains(&creature) && bottom.contains(&land));
        assert_eq!(game.top_library_card(opponent), Some(deeper_spell));
    }
}

#[test]
fn opponent_exile_prefix_bounds_attachment_scans_and_library_bottom_slot_moves() {
    const LENGTH: usize = 96;
    const ATTACHMENTS: usize = 48;

    let artifact = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &EXILE_PREFIX)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let wand = spawn(&mut game, player, artifact, Zone::Battlefield);
    let bearer = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    for _ in 0..ATTACHMENTS {
        let equipment = put(&mut game, opponent, "Short Sword", Zone::Battlefield);
        assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(bearer)));
    }
    for _ in 0..LENGTH {
        put(&mut game, opponent, "Forest", Zone::Library);
    }
    let hidden_spell = put(&mut game, opponent, "Shock", Zone::Library);
    let untouched = game.state.players[opponent.index()].library.to_vec();
    let hit = put(&mut game, opponent, "Opt", Zone::Library);
    let exiles: Vec<_> = (0..LENGTH)
        .map(|_| put(&mut game, opponent, "Island", Zone::Library))
        .collect();

    activate_exile_prefix(&mut game, player, wand);
    Game::take_control_attachment_visits();
    resolve_top(&mut game);
    let attachment_visits = Game::take_control_attachment_visits();
    assert!(
        game.legal_actions()
            .contains(&Action::CastExiledDuringResolution {
                object: game.object_ref(hit),
                face: CastFace::Normal,
            })
    );
    for viewer in [player, opponent] {
        let view = game.observe(viewer);
        for id in exiles.iter().copied().chain([hit]) {
            assert!(
                view.objects
                    .iter()
                    .any(|object| object.id == id && object.zone == Zone::Exile)
            );
        }
        assert!(view.objects.iter().all(|object| object.id != hidden_spell));
    }

    let suffix_top = game.object_ref(hidden_spell);
    game.remember_private_library_top(opponent, opponent, suffix_top);
    assert_eq!(game.private_library_top(player, opponent), None);

    let mut expected_bottom: Vec<_> = exiles.into_iter().rev().chain([hit]).collect();
    let mut rng = game.state.rng;
    rng.shuffle(&mut expected_bottom);
    Game::take_library_bottom_slot_moves();
    act(&mut game, Action::FinishResolutionCasts);
    let slot_moves = Game::take_library_bottom_slot_moves();
    let library = &game.state.players[opponent.index()].library;
    assert_eq!(
        &library[..expected_bottom.len()],
        expected_bottom.as_slice()
    );
    assert_eq!(&library[expected_bottom.len()..], untouched.as_slice());
    assert_eq!(game.state.rng.0, rng.0);
    assert_eq!(
        game.private_library_top(opponent, opponent),
        Some(suffix_top)
    );
    assert_eq!(game.private_library_top(player, opponent), None);
    eprintln!(
        "Chaos Wand, {LENGTH} prefix cards and {ATTACHMENTS} attachments: {attachment_visits} attachment visits, {slot_moves} library slot moves"
    );
    assert!(
        attachment_visits <= ATTACHMENTS * 4,
        "attachment visits: {attachment_visits}"
    );
    assert!(
        slot_moves <= untouched.len() + expected_bottom.len(),
        "library slot moves: {slot_moves}"
    );
}

#[test]
fn opponent_exile_prefix_stops_at_a_prevented_hit_without_revealing_the_suffix() {
    struct ClearPrevention;
    impl Drop for ClearPrevention {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
        }
    }

    let artifact = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &EXILE_PREFIX)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let wand = spawn(&mut game, player, artifact, Zone::Battlefield);
    let hidden_spell = put(&mut game, opponent, "Shock", Zone::Library);
    let prevented = put(&mut game, opponent, "Opt", Zone::Library);
    let prefix = put(&mut game, opponent, "Island", Zone::Library);
    let exact = game.object_ref(prevented);
    let original_prefix = game.object_ref(prefix);
    let _clear = ClearPrevention;
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(exact)));

    activate_exile_prefix(&mut game, player, wand);
    resolve_top(&mut game);

    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.top_library_card(opponent), Some(prevented));
    assert_eq!(game.object_ref(prevented), exact);
    assert_eq!(game.state.players[opponent.index()].library[0], prefix);
    assert_eq!(
        game.object_ref(prefix).generation,
        original_prefix.generation + 2
    );
    assert!(
        game.observe(player)
            .objects
            .iter()
            .all(|object| object.id != hidden_spell)
    );
}

#[test]
fn opponent_exile_prefix_without_an_instant_or_sorcery_returns_the_entire_library() {
    let artifact = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &EXILE_PREFIX)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let wand = spawn(&mut game, player, artifact, Zone::Battlefield);
    let own_library = game.state.players[player.index()].library.clone();
    let mut expected = game.state.players[opponent.index()].library.to_vec();
    activate_exile_prefix(&mut game, player, wand);
    let mut branched = game.clone();
    resolve_top(&mut game);
    resolve_top(&mut branched);

    assert_eq!(game.snapshot(), branched.snapshot());
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.players[player.index()].library, own_library);
    let mut actual = game.state.players[opponent.index()].library.to_vec();
    expected.sort_unstable();
    actual.sort_unstable();
    assert_eq!(actual, expected);
    for id in expected {
        let object = game.object_view(id);
        assert_eq!(object.zone, Zone::Library);
        assert_eq!(object.owner, opponent);
    }
}

const PLAYER_TAX: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::OpponentTargetsController,
    targets: TargetPlan::NONE,
    program: &[Instruction::CounterUnlessPay {
        cost: ManaCost {
            colored: [0; 6],
            generic: 1,
        },
        subject: CounterSubject::RelatedAbilityController,
        exile: false,
        unpaid_skip: 0,
    }],
};
const TOKEN_DEBUFF: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::CreatureTokens,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: -1,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const TARGET_TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[PLAYER_TAX],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::LiveBonus(0, TOKEN_DEBUFF)],
    }],
    extras: &CardExtras {
        live_static_effects: &[TOKEN_DEBUFF],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn targeted_player_tax_tracks_the_exact_spell_and_ability_and_live_tokens() {
    let artifact = Card::from_name("Arcane Signet").unwrap();
    let wand = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &TARGET_TAX), (wand, &EXILE_PREFIX)]);
    for defender in [Player::P0, Player::P1] {
        let opponent = defender.other();
        let mut game = scenario(opponent);
        let source = spawn(&mut game, defender, artifact, Zone::Battlefield);
        let creature = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
        let shock = put(&mut game, opponent, "Shock", Zone::Hand);
        let ability_source = spawn(&mut game, opponent, wand, Zone::Battlefield);

        for controller in [defender, opponent] {
            game.create_tokens(controller, Card::from_catalogue_id(5324), 1, false);
            let token = game.controlled_token_ids(controller).next().unwrap();
            assert_eq!(stats(&game, token), (0, 1));
        }
        assert_eq!(stats(&game, creature), (2, 2));

        let mut object_target = game.clone();
        cast(&mut object_target, shock, Some(Target::Card(creature)));
        assert_eq!(object_target.state.stack.len(), 1);

        let mut ability = game.clone();
        activate_exile_prefix(&mut ability, opponent, ability_source);
        let activated = ability.state.stack[0].id;
        assert_eq!(ability.state.stack[1].related_stack.unwrap().id, activated);
        resolve_top(&mut ability);
        assert_eq!(ability.actor(), Some(opponent));
        act(&mut ability, Action::DeclineResolutionMana);
        assert!(ability.state.stack.is_empty());

        cast(&mut game, shock, Some(Target::Player(defender)));
        let spell = game.state.stack[0].id;
        assert_eq!(game.state.stack[1].related_stack.unwrap().id, spell);
        resolve_top(&mut game);
        assert_eq!(game.actor(), Some(opponent));
        let mut declined = game.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        assert!(declined.state.stack.is_empty());
        assert_eq!(declined.object_view(shock).zone, Zone::Graveyard);
        choose(&mut game, |action| {
            matches!(action, Action::PayResolutionMana { .. })
        });
        assert_eq!(game.state.stack.last().unwrap().id, spell);
        resolve_top(&mut game);
        assert_eq!(game.state.players[defender.index()].life, 18);
        game.move_object(source, Zone::Graveyard);
        for controller in [defender, opponent] {
            let token = game.controlled_token_ids(controller).next().unwrap();
            assert_eq!(stats(&game, token), (1, 1));
        }
    }
}

const CLEANSE_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[
            Instruction::RemoveAllCounters,
            Instruction::PreventCountersOnTargetsWhileSourceRemains,
        ],
    }],
    ..CardRules::EMPTY
};
const CLEANSE_PLAYER: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[
            Instruction::RemoveAllPlayerCounters(PlayerSet::Targeted),
            Instruction::PreventCountersOnTargetsWhileSourceRemains,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn counter_prohibitions_follow_exact_recipients_and_end_permanently_with_the_source() {
    let permanent_source = Card::from_name("Grizzly Bears").unwrap();
    let player_source = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[
        (permanent_source, &CLEANSE_CREATURE),
        (player_source, &CLEANSE_PLAYER),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let target = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let nearby = put(&mut game, opponent, "Goblin Piker", Zone::Battlefield);
        let permanent_cleanser = spawn(&mut game, player, permanent_source, Zone::Hand);
        let player_cleanser = spawn(&mut game, player, player_source, Zone::Hand);

        let add_counters = |game: &mut Game| {
            let changes = [target, nearby]
                .into_iter()
                .map(|id| (game.object_ref(id), Counters::of(CounterKind::PlusOne, 1)))
                .collect();
            game.effect_counters_with_players(
                changes,
                [[1; 5]; 2],
                player,
                replacements::ResumeMode::Pending,
            );
            if game.state.replacements.is_some() {
                assert!(!game.advance_replacements(false));
            }
        };
        add_counters(&mut game);
        assert_eq!(game.counter_count(target, CounterKind::PlusOne), 1);
        assert_eq!(
            game.state.players[opponent.index()]
                .player_counters()
                .poison,
            1
        );

        for (source, target) in [
            (permanent_cleanser, Target::Card(target)),
            (player_cleanser, Target::Player(opponent)),
        ] {
            cast(&mut game, source, None);
            resolve_top(&mut game);
            act(&mut game, Action::ChooseTarget { target });
            resolve_top(&mut game);
        }
        assert_eq!(game.counter_count(target, CounterKind::PlusOne), 0);
        assert_eq!(
            game.state.players[opponent.index()].player_counters(),
            PlayerCounters::default()
        );
        assert_eq!(
            game.observe(opponent).source_linked_effects.unwrap().len(),
            2
        );
        add_counters(&mut game);
        assert_eq!(game.counter_count(target, CounterKind::PlusOne), 0);
        assert_eq!(game.counter_count(nearby, CounterKind::PlusOne), 2);
        assert_eq!(
            game.state.players[opponent.index()].player_counters(),
            PlayerCounters::default()
        );
        assert_eq!(
            game.state.players[player.index()].player_counters().poison,
            2
        );

        let mut target_reenters = game.clone();
        target_reenters.move_object(target, Zone::Exile);
        target_reenters.move_object(target, Zone::Battlefield);
        add_counters(&mut target_reenters);
        assert_eq!(
            target_reenters.counter_count(target, CounterKind::PlusOne),
            1
        );
        assert_eq!(
            target_reenters.state.players[opponent.index()]
                .player_counters()
                .poison,
            0
        );

        game.phase_out_batch(&[permanent_cleanser, player_cleanser]);
        game.phase_in_for_untap(player);
        add_counters(&mut game);
        assert_eq!(game.counter_count(target, CounterKind::PlusOne), 1);
        for kind in PlayerCounterKind::ALL {
            assert_eq!(game.state.players[opponent.index()].player_counter(kind), 1);
        }
    }
}

#[test]
fn counter_removal_resolves_even_if_its_source_leaves_before_it_can_prohibit() {
    let source_card = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(source_card, &CLEANSE_PLAYER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, source_card, Zone::Hand);
    game.state.players[opponent.index()].add_player_counter(PlayerCounterKind::Energy, 3);
    cast(&mut game, source, None);
    resolve_top(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    game.move_object(source, Zone::Graveyard);
    resolve_top(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].player_counter(PlayerCounterKind::Energy),
        0
    );
    assert!(!game.player_counters_prohibited(opponent, PlayerCounterKind::Energy));
    assert!(game.observe(opponent).source_linked_effects.is_none());
}
#[test]
fn counter_rules_for_other_recipients_do_not_multiply_board_query_work() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let unrelated: Vec<_> = (0..96)
        .map(|_| put(&mut game, player, "Hill Giant", Zone::Battlefield))
        .collect();
    let probed: Vec<_> = (0..64)
        .map(|_| put(&mut game, player, "Goblin Piker", Zone::Battlefield))
        .collect();
    let under_fixed_budget = |game: &Game| {
        Game::limit_next_legality_check(256);
        game.check_work(|| {
            for &card in &probed {
                assert!(!replacements::counters_prohibited(
                    game,
                    game.object_ref(card)
                ));
            }
        })
        .is_some()
    };
    assert!(under_fixed_budget(&game));
    let source = game.object_ref(source);
    let recipients = unrelated
        .into_iter()
        .map(|id| game.object_ref(id))
        .collect();
    game.install_source_linked_effects(
        source,
        player,
        SourceLinkedEffectKind::PreventPermanentCounters,
        recipients,
    );
    assert!(
        under_fixed_budget(&game),
        "unrelated prohibitions spent the fixed 256-unit query budget"
    );

    let budget_world = game.clone();
    let original_index = budget_world
        .state
        .roles
        .as_ref()
        .unwrap()
        .counter_prohibitions
        .as_ref()
        .unwrap();
    Game::limit_next_legality_check(256);
    let cleaned = budget_world.check_work(|| {
        for &id in &probed {
            game.forget_source_linked_effects(game.object_ref(id));
        }
    });
    assert_eq!(
        cleaned,
        Some(()),
        "unrelated departures rescanned all prohibitions"
    );
    let shared_index = game
        .state
        .roles
        .as_ref()
        .unwrap()
        .counter_prohibitions
        .as_ref()
        .unwrap();
    assert!(std::sync::Arc::ptr_eq(original_index, shared_index));
    assert_eq!(
        game.observe(player).source_linked_effects.unwrap().len(),
        96
    );
    game.move_object(source.card, Zone::Exile);
    assert!(game.observe(player).source_linked_effects.is_none());
    assert_eq!(
        budget_world
            .observe(player)
            .source_linked_effects
            .unwrap()
            .len(),
        96
    );
}

#[test]
fn targeted_player_tax_charges_the_associated_stacks_current_controller() {
    let artifact = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &TARGET_TAX)]);
    let defender = Player::P0;
    let attacker = defender.other();
    let mut game = scenario(attacker);
    spawn(&mut game, defender, artifact, Zone::Battlefield);
    let shock = put(&mut game, attacker, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(defender)));
    let original = game.state.stack[0].id;
    assert_eq!(
        game.state.stack[1].related_stack.unwrap().controller,
        attacker
    );
    // Apply a change in control to the same live stack incarnation.
    game.state.stack[0].controller = defender;
    resolve_top(&mut game);
    assert_eq!(game.actor(), Some(defender));
    act(&mut game, Action::DeclineResolutionMana);
    assert!(game.state.stack.iter().all(|packet| packet.id != original));
}

#[test]
fn opponent_exile_cast_pays_the_hit_cards_mandatory_additional_cost() {
    let artifact = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &EXILE_PREFIX)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let wand = spawn(&mut game, player, artifact, Zone::Battlefield);
    let own_discard = put(&mut game, player, "Forest", Zone::Hand);
    let opposing_hand = put(&mut game, opponent, "Swamp", Zone::Hand);
    let deeper = put(&mut game, opponent, "Shock", Zone::Library);
    let hit = put(&mut game, opponent, "Thrill of Possibility", Zone::Library);
    let prefix = put(&mut game, opponent, "Island", Zone::Library);
    activate_exile_prefix(&mut game, player, wand);
    game.state.players[player.index()].mana = [0; 6];
    resolve_top(&mut game);

    let offer = Action::CastExiledDuringResolution {
        object: game.object_ref(hit),
        face: CastFace::Normal,
    };
    act(&mut game, offer);
    for _ in 0..10 {
        if game.state.pending == Pending::Priority {
            break;
        }
        if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
            act(&mut game, Action::FinishResolutionCasts);
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::PayCosts { .. }
                    | Action::BeginOrderedCosts
                    | Action::ChooseAdditionalCost { .. }
                    | Action::ChooseSpellCost { .. }
            )
        });
    }
    assert_eq!(game.object_view(own_discard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opposing_hand).zone, Zone::Hand);
    assert_eq!(game.object_view(hit).zone, Zone::Stack);
    assert_eq!(game.state.stack.last().unwrap().controller, player);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.method, CastMethod::Free);
    assert_eq!(cast.origin, Zone::Exile);
    assert_eq!(cast.payment, [0; 6]);
    assert_eq!(
        game.state.players[opponent.index()].library.first(),
        Some(&prefix)
    );
    assert_eq!(game.top_library_card(opponent), Some(deeper));
}
