//! Rules fixtures for Rakdos spell payments and exact entry receipts.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const SOURCE: &str = "Appendage Amalgam";
const BLACK: Mana = [0, 0, 1, 0, 0, 0];
const LOW_COST: ManaCost = ManaCost {
    colored: BLACK,
    generic: 0,
};
const PRINTED_COST: ManaCost = ManaCost {
    generic: 2,
    ..LOW_COST
};
const DEARER_COST: ManaCost = ManaCost {
    generic: 3,
    ..LOW_COST
};

const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        spectacle_cost: Some(LOW_COST),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfSpectaclePaid {
                paid: false,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 1),
            Instruction::IfSpectaclePaid {
                paid: true,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    }],
    ..CardRules::EMPTY
};
const EQUAL: CardRules = CardRules {
    extras: &CardExtras {
        spectacle_cost: Some(PRINTED_COST),
        ..CardExtras::EMPTY
    },
    ..RULES
};
const DEARER: CardRules = CardRules {
    extras: &CardExtras {
        spectacle_cost: Some(DEARER_COST),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfSpectacleEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..RULES
};
const ADDITIONAL: CardRules = CardRules {
    extras: &CardExtras {
        spectacle_cost: Some(LOW_COST),
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Discard,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 0,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..RULES
};

fn cost_choice(game: &Game, player: Player, spectacle: bool) -> Action {
    let route = game
        .observe(player)
        .cost_choices
        .into_iter()
        .find(|choice| choice.spectacle == spectacle)
        .expect("eligible spell cost route");
    Action::ChooseSpellCost { cost: route.index }
}

fn pick_cost(game: &mut Game, player: Player, spectacle: bool) {
    let choice = cost_choice(game, player, spectacle);
    act(game, choice);
}

fn cast_used_spectacle(game: &Game) -> bool {
    game.state.stack.last().unwrap().cast.unwrap().spectacle
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn spectacle_uses_gross_opposing_life_loss_and_ordinary_timing_in_both_seats() {
    let _fixture = fixture_rules::activate(&[(Card::from_name(SOURCE).unwrap(), &RULES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let card = put(&mut game, player, SOURCE, Zone::Hand);
        game.state.players[player.index()].mana = BLACK;
        let announce = Action::AnnounceCast { card };
        reject(&mut game, announce.clone());
        game.lose_life(player, 1);
        reject(&mut game, announce.clone());

        let opponent = player.other();
        game.pay_life(opponent, 2);
        game.gain_life(opponent, 2);
        assert_eq!(game.state.players[opponent.index()].life, 20);
        let mut off_turn = game.clone();
        off_turn.state.active = opponent;
        reject(&mut off_turn, announce.clone());
        let mut later = game.clone();
        later.begin_turn();
        later.begin_step(Step::Main1);
        later.state.players[player.index()].mana = BLACK;
        reject(&mut later, announce.clone());

        act(&mut game, announce);
        let choices = game.observe(player).cost_choices;
        assert_eq!(choices.len(), 1);
        assert!(choices[0].spectacle);
        assert_eq!(choices[0].cost, LOW_COST);
        pick_cost(&mut game, player, true);
        pay(&mut game);
        assert!(cast_used_spectacle(&game));
        assert_eq!(game.state.stack.last().unwrap().mana_value(), 3);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 22);
    }
}

#[test]
fn spectacle_preserves_equal_prices_and_the_ordinary_route_on_owned_branches() {
    let source = Card::from_name(SOURCE).unwrap();
    for (rules, payoff) in [(&EQUAL, 1), (&DEARER, 0)] {
        let _fixture = fixture_rules::activate(&[(source, rules)]);
        let player = Player::P0;
        let mut parent = scenario(player);
        parent.lose_life(player.other(), 1);
        let card = put(&mut parent, player, SOURCE, Zone::Hand);
        act(&mut parent, Action::AnnounceCast { card });
        let choices = parent.observe(player).cost_choices;
        assert_eq!(choices.len(), 2);
        assert_eq!(choices[0].cost, PRINTED_COST);
        assert!(!choices[0].spectacle);
        assert_eq!(Some(choices[1].cost), rules.extras.spectacle_cost);
        assert!(choices[1].spectacle);
        assert!(parent.observe(player.other()).cost_choices.is_empty());
        reject(&mut parent, Action::ChooseSpellCost { cost: u16::MAX });
        let action = cost_choice(&parent, player, true);
        let index = parent
            .legal_actions()
            .iter()
            .position(|candidate| *candidate == action)
            .unwrap();
        let saved = parent.snapshot();
        let mut raw = parent.clone();
        let mut indexed = parent.clone();
        drop(parent);

        act(&mut raw, action);
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        pay(&mut raw);
        pay(&mut indexed);
        assert!(cast_used_spectacle(&raw));
        settle(&mut raw);
        settle(&mut indexed);
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(raw.state.players[player.index()].life, 23);

        indexed.restore(&saved).unwrap();
        pick_cost(&mut indexed, player, false);
        pay(&mut indexed);
        assert!(!cast_used_spectacle(&indexed));
        settle(&mut indexed);
        assert_eq!(indexed.state.players[player.index()].life, 20 + payoff);
        assert_eq!(raw.state.players[player.index()].life, 23);
    }
}

#[test]
fn spectacle_supports_ordinary_paid_origins_and_keeps_required_additional_costs() {
    let _fixture = fixture_rules::activate(&[(Card::from_name(SOURCE).unwrap(), &ADDITIONAL)]);
    let player = Player::P0;
    for origin in [Zone::Hand, Zone::Exile, Zone::Graveyard] {
        let mut game = scenario(player);
        game.lose_life(player.other(), 1);
        game.state.players[player.index()].mana = BLACK;
        let card = put(&mut game, player, SOURCE, origin);
        let exact = game.object_ref(card);
        if origin == Zone::Exile {
            game.grant_exile_play_permission(player, exact, false);
        }
        if origin == Zone::Graveyard {
            let marker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
            let mut permission = game.activation_item(player, marker, 0);
            permission.targets = vec![game.bind_target(Target::Card(card))];
            game.grant_graveyard_cast(&permission, GraveyardCastKind::Cast);
        }
        let announce = if origin == Zone::Exile {
            Action::AnnounceExile { card }
        } else {
            Action::AnnounceCast { card }
        };
        reject(&mut game, announce.clone());
        let discard = put(&mut game, player, "Forest", Zone::Hand);
        let object = game.object_ref(discard);
        act(&mut game, announce);
        pick_cost(&mut game, player, true);
        act(&mut game, Action::ChooseAdditionalCost { object });
        pay(&mut game);
        assert!(cast_used_spectacle(&game));
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 23);
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    }

    let mut free = scenario(player);
    free.lose_life(player.other(), 1);
    let card = put(&mut free, player, SOURCE, Zone::Exile);
    let discard = put(&mut free, player, "Forest", Zone::Hand);
    let object = free.object_ref(discard);
    free.grant_exile_free_permission(player, free.object_ref(card));
    act(
        &mut free,
        Action::AnnounceExileFree {
            card,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    assert!(free.observe(player).cost_choices.is_empty());
    act(&mut free, Action::ChooseAdditionalCost { object });
    pay(&mut free);
    assert!(!cast_used_spectacle(&free));
    settle(&mut free);
    assert_eq!(free.state.players[player.index()].life, 21);
    assert_eq!(free.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn spectacle_creature_spell_copy_inherits_selection_and_reentry_starts_fresh() {
    let _fixture = fixture_rules::activate(&[(Card::from_name(SOURCE).unwrap(), &RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let engine = put(&mut game, player, "Lithoform Engine", Zone::Battlefield);
    let card = put(&mut game, player, SOURCE, Zone::Hand);
    game.lose_life(player.other(), 1);
    act(&mut game, Action::AnnounceCast { card });
    pick_cost(&mut game, player, true);
    pay(&mut game);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: engine,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(card),
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    assert!(game.state.stack.last().unwrap().is_copy);
    assert!(cast_used_spectacle(&game));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 26);

    let paid = game.object_ref(card);
    game.move_object(card, Zone::Exile);
    game.move_object(card, Zone::Battlefield);
    assert_ne!(game.object_ref(card), paid);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 27);
}

#[test]
fn graveyard_return_requires_own_turn_and_gross_opposing_life_loss_at_announcement() {
    const RECURSION: CardRules = CardRules {
        effect: Effect::Creature(2, 1),
        entry: EntryTapped::Always,
        activated: &[ActivatedAbility {
            guard: ActivationGuard::OwnTurnAfterOpponentLifeLoss,
            origin: ActivationOrigin::Graveyard,
            cost: ActivationCost {
                colored: BLACK,
                generic: 1,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::from_name(SOURCE).unwrap(), &RECURSION)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let card = put(&mut game, player, SOURCE, Zone::Graveyard);
        let action = Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut game, action.clone());
        game.lose_life(player, 1);
        reject(&mut game, action.clone());
        game.pay_life(player.other(), 1);
        game.gain_life(player.other(), 1);
        game.state.active = player.other();
        reject(&mut game, action.clone());
        game.state.active = player;
        game.state.step = Step::Upkeep;
        act(&mut game, action);
        pay(&mut game);

        let mut stale = game.clone();
        let original = stale.object_ref(card);
        stale.move_object(card, Zone::Exile);
        stale.move_object(card, Zone::Graveyard);
        settle(&mut stale);
        assert_ne!(stale.object_ref(card), original);
        assert_eq!(stale.object_view(card).zone, Zone::Graveyard);

        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
}

const LINKED_PLAY: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLinkedExileOnOwnTurnAfterOpponentLifeLoss],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileTopLibraryRememberLinked {
            players: PlayerSet::Controller,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn linked_life_loss_play_uses_live_controller_and_exact_face_up_incarnations() {
    let _fixture =
        fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &LINKED_PLAY)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Library);
    let sorcery = put(&mut game, player, "Divination", Zone::Library);
    let spell = put(&mut game, player, "Shock", Zone::Library);
    for card in [spell, sorcery, land] {
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        assert!(game.observe(opponent).objects.iter().any(|view| {
            view.reference == game.object_ref(card) && view.card == game.object_view(card).card
        }));
    }
    let exact_source = game.object_ref(source);
    let cast = Action::AnnounceExile { card: spell };
    let cast_sorcery = Action::AnnounceExile { card: sorcery };
    let land_play = Action::PlayLand { card: land };
    reject(&mut game, cast.clone());
    game.lose_life(player, 1);
    reject(&mut game, cast.clone());
    game.pay_life(opponent, 1);
    game.gain_life(opponent, 1);
    assert!(game.legal_actions().contains(&cast));
    reject(&mut game, cast_sorcery.clone());
    reject(&mut game, land_play.clone());

    game.begin_step(Step::Main1);
    assert!(game.legal_actions().contains(&cast_sorcery));
    assert!(game.legal_actions().contains(&land_play));
    let mut face_down = game.clone();
    face_down.remember_face_down_exile(game.object_ref(spell), 1 << player.index(), None);
    reject(&mut face_down, cast.clone());
    let mut off_turn = game.clone();
    off_turn.state.active = opponent;
    reject(&mut off_turn, cast.clone());
    let mut spent_land = game.clone();
    spent_land.state.land_played = true;
    reject(&mut spent_land, land_play.clone());
    let mut later = game.clone();
    later.begin_turn();
    later.begin_step(Step::Main1);
    reject(&mut later, cast.clone());
    reject(&mut later, land_play.clone());

    let mut source_reentered = game.clone();
    source_reentered.move_object(source, Zone::Exile);
    source_reentered.move_object(source, Zone::Battlefield);
    assert_ne!(source_reentered.object_ref(source), exact_source);
    reject(&mut source_reentered, cast.clone());
    reject(&mut source_reentered, land_play.clone());
    let mut card_reentered = game.clone();
    card_reentered.move_object(spell, Zone::Graveyard);
    card_reentered.move_object(spell, Zone::Exile);
    reject(&mut card_reentered, cast.clone());

    game.change_controller(exact_source, opponent);
    reject(&mut game, cast.clone());
    game.state.active = opponent;
    game.state.priority = opponent;
    assert_eq!(game.object_view(land).owner, player);
    assert!(game.legal_actions().contains(&cast));
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == land_play)
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, land_play);
    indexed
        .apply_index(opponent, indexed.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(land).controller, opponent);
    act(&mut game, cast);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 17);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
}

const FONT_NAME: &str = "Deeproot Pilgrimage";
const FONT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifePaid {
            relation: CastRelation::You,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersScaled {
            subject: Subject::Source,
            kind: CounterKind::Blood,
            amount: AmountValue::LifeEventAmount,
        }],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: BLACK,
            generic: 1,
            remove: Some((Some(CounterKind::Blood), 4)),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[Instruction::Destroy],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const LIFE_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            life: 1,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed(BLACK))],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn activate_font(font: CardId) -> Action {
    Action::AnnounceActivate {
        card: font,
        ability: 0,
        counter_payment: Counters::of(CounterKind::Blood, 4),
    }
}

#[test]
fn blood_counters_follow_actual_entry_and_phyrexian_payments_and_pay_the_named_cost() {
    let _fixture = fixture_rules::activate(&[(Card::from_name(FONT_NAME).unwrap(), &FONT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let font = put(&mut game, player, FONT_NAME, Zone::Battlefield);
        let crypt = put(&mut game, player, "Blood Crypt", Zone::Hand);
        let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        act(&mut game, Action::PlayLand { card: crypt });
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseEntryLife { pay: false });
        settle(&mut declined);
        assert_eq!(declined.counter_count(font, CounterKind::Blood), 0);

        act(&mut game, Action::ChooseEntryLife { pay: true });
        settle(&mut game);
        assert_eq!(game.counter_count(font, CounterKind::Blood), 2);
        game.add_counter(font, CounterKind::Bloodstain, 4);
        game.lose_life(player, 3);
        let damage = game.damage_source(victim);
        game.apply_damage_batch(&[DamageEvent {
            source: damage,
            target: Target::Player(player),
            amount: 1,
            combat: false,
            preventable: true,
        }]);
        game.pay_life(player.other(), 2);
        game.pay_life(player, 0);
        assert!(game.state.pending_triggers.is_empty());
        reject(&mut game, activate_font(font));

        let jace = put(&mut game, player, "Jace, the Perfected Mind", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: jace });
        let cost = game
            .observe(player)
            .cost_choices
            .iter()
            .find(|option| option.phyrexian_life == Some(2))
            .unwrap()
            .index;
        act(&mut game, Action::ChooseSpellCost { cost });
        act(&mut game, Action::BeginOrderedCosts);
        for clause in [CastCostClause::Life(2), CastCostClause::Mana] {
            let index = game
                .state
                .announcing
                .as_ref()
                .unwrap()
                .cast_costs
                .as_ref()
                .unwrap()
                .clauses
                .iter()
                .position(|row| row.clause == clause && !row.paid)
                .unwrap() as u16;
            act(&mut game, Action::ChooseCastCost { clause: index });
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.counter_count(font, CounterKind::Blood), 4);

        act(&mut game, activate_font(font));
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        pay(&mut game);
        assert_eq!(game.counter_count(font, CounterKind::Blood), 0);
        assert_eq!(game.counter_count(font, CounterKind::Bloodstain), 4);
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    }
}

#[test]
fn life_payment_observers_distinguish_replacement_of_payment_from_doubled_loss() {
    let _fixture = fixture_rules::activate(&[(Card::from_name(FONT_NAME).unwrap(), &FONT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let observer = put(&mut game, player, FONT_NAME, Zone::Battlefield);
    put(
        &mut game,
        opponent,
        "Bloodletter of Aclazotz",
        Zone::Battlefield,
    );
    game.pay_life(player, 2);
    assert_eq!(game.state.players[player.index()].life, 16);
    let trigger = game.state.pending_triggers.last().unwrap();
    assert_eq!(trigger.life_event.unwrap().amount, 2);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.counter_count(observer, CounterKind::Blood), 2);

    let ashiok = put(
        &mut game,
        player,
        "Ashiok, Wicked Manipulator",
        Zone::Battlefield,
    );
    game.add_counter(ashiok, CounterKind::Loyalty, 5);
    let library_before = game.state.players[player.index()].library.len();
    game.pay_life(player, 3);
    assert_eq!(game.state.players[player.index()].life, 16);
    assert_eq!(
        game.state.players[player.index()].library.len(),
        library_before - 3
    );
    assert!(game.state.pending_triggers.is_empty());
    assert_eq!(game.counter_count(observer, CounterKind::Blood), 2);

    let counters = Counters::of(CounterKind::Blood, 8);
    let encoded = serde_json::to_value(&counters).unwrap();
    assert_eq!(
        serde_json::from_value::<Counters>(encoded).unwrap(),
        counters
    );
    let action = Action::ChooseCreatureCounterCost {
        object: game.object_ref(observer),
        counter: CounterKind::Blood,
    };
    let encoded = serde_json::to_value(&action).unwrap();
    assert_eq!(encoded["counter"], "Blood");
    assert_eq!(serde_json::from_value::<Action>(encoded).unwrap(), action);
}

#[test]
fn retained_mana_replays_life_payment_once_and_funding_quotes_emit_no_payment() {
    let _fixture = fixture_rules::activate(&[
        (Card::from_name(FONT_NAME).unwrap(), &FONT),
        (Card::from_name("Short Bow").unwrap(), &LIFE_MANA),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let font = put(&mut game, player, FONT_NAME, Zone::Battlefield);
    let source = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.state.players[player.index()].mana = [0; 6];
    let saved = game.snapshot();
    reject(&mut game, activate_font(font));
    assert_eq!(game.snapshot(), saved);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.counter_count(font, CounterKind::Blood), 0);

    game.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        game.state.clone(),
        player,
        spell,
    )));
    record_mana_receipt(
        &mut game,
        Action::ActivateMana {
            card: source,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: BLACK,
        },
    );
    assert_eq!(game.state.players[player.index()].life, 19);
    assert_eq!(game.state.pending_triggers.len(), 1);
    let receipt = game.state.pending_triggers[0].life_event.unwrap();
    assert_eq!(receipt.amount, 1);
    game.finish_cast_rollback(false);
    for keep in [false, true] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseManaRollback { keep });
        settle(&mut branch);
        assert_eq!(
            branch.state.players[player.index()].life,
            20 - i128::from(keep)
        );
        assert_eq!(
            branch.counter_count(font, CounterKind::Blood),
            u64::from(keep)
        );
    }
}

const SHAMAN_NAME: &str = "Hill Giant";
const SHAMAN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::NonmanaBattlefieldAbilityActivatedBy {
            relation: CastRelation::Opponent,
            kinds: 1 | 2 | 16,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayers(PlayerSet::EventPlayer, 1)],
    }],
    ..CardRules::EMPTY
};
const LIFE_ABILITY: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const LAND_WITH_ABILITIES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        LIFE_ABILITY,
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..LIFE_ABILITY
        },
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..LIFE_ABILITY
        },
        ActivatedAbility {
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            }),
            program: &[Instruction::AddMana(ManaProduction::Fixed(BLACK))],
            ..LIFE_ABILITY
        },
    ],
    ..CardRules::EMPTY
};
const ANIMATING_WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AnimateSource(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                base: Some((3, 3)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            })],
            ..LIFE_ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            ..LIFE_ABILITY
        },
    ],
    ..CardRules::EMPTY
};

fn commit_fixture_activation(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn filtered_nonmana_observers_use_battlefield_origin_and_fire_before_the_ability() {
    let land_name = "Terramorphic Expanse";
    let _fixture = fixture_rules::activate(&[
        (Card::from_name(SHAMAN_NAME).unwrap(), &SHAMAN),
        (Card::from_name(land_name).unwrap(), &LAND_WITH_ABILITIES),
    ]);
    for actor in [Player::P0, Player::P1] {
        let mut game = scenario(actor);
        let own = put(&mut game, actor, SHAMAN_NAME, Zone::Battlefield);
        let observer = put(&mut game, actor.other(), SHAMAN_NAME, Zone::Battlefield);
        let land = put(&mut game, actor, land_name, Zone::Battlefield);
        let hand_card = put(&mut game, actor, land_name, Zone::Hand);
        let grave_card = put(&mut game, actor, land_name, Zone::Graveyard);
        let forest = put(&mut game, actor, "Forest", Zone::Battlefield);
        act(&mut game, Action::TapMana { card: forest });
        assert!(game.state.stack.is_empty());

        for (card, ability) in [(hand_card, 1), (grave_card, 2)] {
            commit_fixture_activation(&mut game, card, ability);
            assert_eq!(game.state.stack.len(), 1);
            settle(&mut game);
        }
        assert_eq!(game.state.players[actor.index()].life, 26);

        commit_fixture_activation(&mut game, land, 0);
        assert_eq!(game.state.stack.len(), 2);
        assert_eq!(
            game.state.stack.last().unwrap().source.unwrap().id,
            observer
        );
        assert_ne!(game.state.stack.last().unwrap().source.unwrap().id, own);
        pass_pair(&mut game);
        assert_eq!(game.state.players[actor.index()].life, 25);
        settle(&mut game);
        assert_eq!(game.state.players[actor.index()].life, 28);

        commit_fixture_activation(&mut game, land, 3);
        assert_eq!(game.state.stack.len(), 2);
        assert_eq!(
            game.state.stack.last().unwrap().source.unwrap().id,
            observer
        );
        settle(&mut game);
        assert_eq!(game.state.players[actor.index()].life, 27);
    }
}

#[test]
fn filtered_nonmana_observers_use_the_exact_departing_effective_source() {
    let walker_name = "Ajani, Strength of the Pride";
    let _fixture = fixture_rules::activate(&[
        (Card::from_name(SHAMAN_NAME).unwrap(), &SHAMAN),
        (Card::from_name(walker_name).unwrap(), &ANIMATING_WALKER),
    ]);
    let mut game = scenario(Player::P0);
    let observer = put(&mut game, Player::P1, SHAMAN_NAME, Zone::Battlefield);
    let walker = put(&mut game, Player::P0, walker_name, Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    assert!(!game.is_creature(walker));

    commit_fixture_activation(&mut game, walker, 0);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert!(game.is_creature(walker));

    let departed = game.object_ref(walker);
    commit_fixture_activation(&mut game, walker, 1);
    assert_eq!(game.state.objects[walker as usize].zone, Zone::Graveyard);
    assert_ne!(game.object_ref(walker), departed);
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().id,
        observer
    );
    assert_eq!(game.state.stack[0].source.unwrap().object, departed);
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 22);
}

const HAUNT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardEntersGraveyard(CastRelation::Opponent),
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn related_graveyard_arrivals_count_each_physical_card_by_owner_after_a_batch() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &HAUNT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let yours = put(&mut game, player, "Shock", Zone::Hand);
        let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        game.change_controller(game.object_ref(creature), player);
        let land = put(&mut game, opponent, "Island", Zone::Library);
        let instant = put(&mut game, opponent, "Shock", Zone::Hand);
        let token = game.create_token_batch_capture(
            opponent,
            Card::from_catalogue_id(5290),
            1,
            false,
            None,
            true,
        )[0];
        let copy = put(&mut game, opponent, "Shock", Zone::Stack);
        game.state.objects[copy as usize].copy_kind = CopyKind::Spell;
        let already = put(&mut game, opponent, "Shock", Zone::Graveyard);
        let original = game.object_ref(already);
        let events = game.move_objects_raw(
            &[yours, creature, land, instant, token.card, copy],
            Zone::Graveyard,
        );
        game.finish_zone_events(&events, &[]);
        assert_eq!(game.object_ref(already), original);
        let mut receipts: Vec<_> = game
            .state
            .pending_triggers
            .iter()
            .map(|item| item.event_object.as_ref().unwrap().object)
            .collect();
        receipts.sort_unstable_by_key(|object| object.card);
        assert_eq!(
            receipts,
            [creature, land, instant].map(|id| game.object_ref(id))
        );
        game.prepare_triggers();
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        settle(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), 3);
    }
}

#[test]
fn related_graveyard_arrivals_use_post_move_observers_and_real_destinations() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &HAUNT)]);
    let mut game = scenario(Player::P0);
    let source = put(&mut game, Player::P0, "Grizzly Bears", Zone::Battlefield);
    let creature = put(&mut game, Player::P1, "Bear Cub", Zone::Battlefield);
    let replacement = put(
        &mut game,
        Player::P0,
        "Leyline of the Void",
        Zone::Battlefield,
    );
    game.move_object(creature, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    assert!(game.state.pending_triggers.is_empty());
    game.move_object(replacement, Zone::Exile);

    let mut suppressed = game.clone();
    put(
        &mut suppressed,
        Player::P1,
        "Hushbringer",
        Zone::Battlefield,
    );
    let dying = put(&mut suppressed, Player::P1, "Bear Cub", Zone::Battlefield);
    suppressed.move_object(dying, Zone::Graveyard);
    assert_eq!(suppressed.object_view(dying).zone, Zone::Graveyard);
    assert!(suppressed.state.pending_triggers.is_empty());
    let discarded = put(&mut suppressed, Player::P1, "Shock", Zone::Hand);
    suppressed.move_object(discarded, Zone::Graveyard);
    suppressed.prepare_triggers();
    settle(&mut suppressed);
    assert_eq!(suppressed.counter_count(source, CounterKind::PlusOne), 1);

    let dying = put(&mut game, Player::P1, "Bear Cub", Zone::Battlefield);
    let sources = game.death_trigger_sources();
    let events = game.move_objects_raw(&[source, dying], Zone::Graveyard);
    game.finish_zone_events(&events, &sources);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(dying).zone, Zone::Graveyard);
    assert!(game.state.pending_triggers.is_empty());
}

const RUIN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ProhibitBlocksByPowerThisTurn {
            players: PlayerSet::Opponent,
            maximum: AmountValue::Stat(StatValue::ControlledPermanentCounters {
                kinds: 1,
                kind: CounterKind::PlusOne,
            }),
        }],
    }],
    ..CardRules::EMPTY
};

fn enter_ruin(game: &mut Game, controller: Player) -> CardId {
    let ruin = put(game, controller, "Grizzly Bears", Zone::Hand);
    game.move_object(ruin, Zone::Battlefield);
    game.prepare_triggers();
    settle(game);
    ruin
}

fn declare_rakdos_attacker(game: &mut Game, attacker: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    pass_pair(game);
    assert_eq!(game.state.pending, Pending::Blockers);
}

#[test]
fn blocker_power_ceiling_freezes_counter_total_and_uses_live_opposing_power_and_control() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &RUIN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let holder = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.add_counter(holder, CounterKind::PlusOne, 2);
        game.add_counter(holder, CounterKind::Shield, 4);
        let artifact = put(&mut game, player, "Short Bow", Zone::Battlefield);
        game.add_counter(artifact, CounterKind::PlusOne, 9);
        let rising = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let falling = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let ruin = enter_ruin(&mut game, player);
        let mut ceilings = [None; 2];
        ceilings[opponent.index()] = Some(2);
        for viewer in [player, opponent] {
            assert_eq!(
                game.observe(viewer)
                    .blocker_power_ceiling_by_controller_this_turn,
                Some(ceilings)
            );
        }

        let late = put(&mut game, opponent, "Bear Cub", Zone::Hand);
        game.move_object(late, Zone::Battlefield);
        game.move_object(ruin, Zone::Exile);
        game.add_counter(holder, CounterKind::PlusOne, 7);
        game.add_counter(rising, CounterKind::PlusOne, 1);
        let shrink = put(&mut game, player, "Disfigure", Zone::Hand);
        cast(&mut game, shrink, Some(Target::Card(falling)));
        settle(&mut game);
        assert_eq!(game.stats(falling).power, 1);

        let required = put(&mut game, player, "Joraga Invocation", Zone::Hand);
        cast(&mut game, required, None);
        settle(&mut game);
        declare_rakdos_attacker(&mut game, attacker);
        let block = |blocker| Action::Block { attacker, blocker };
        reject(&mut game, block(late));
        reject(&mut game, block(falling));

        let checkpoint = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == block(rising))
            .unwrap();
        let mut indexed = game.clone();
        act(&mut game, block(rising));
        indexed
            .apply_index(opponent, indexed.revision(), index)
            .unwrap();
        assert_eq!(game.snapshot(), indexed.snapshot());
        act(&mut game, Action::FinishBlockers);
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.snapshot(), checkpoint);
        reject(&mut indexed, block(late));

        indexed.change_controller(indexed.object_ref(late), player);
        indexed.state.active = opponent;
        assert!(indexed.can_be_blocker(late));

        game.finish_cleanup();
        assert_eq!(
            game.observe(opponent)
                .blocker_power_ceiling_by_controller_this_turn,
            None
        );
    }
}

#[test]
fn zero_blocker_power_ceiling_handles_signed_power_without_undoing_prior_blocks() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &RUIN)]);
    let mut game = scenario(Player::P0);
    let attacker = put(&mut game, Player::P0, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, Player::P1, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, Player::P1, "Bear Cub", Zone::Battlefield);
    game.state.objects[blocker as usize].growth.power = -3;
    game.state.objects[other as usize].growth.power = -2;
    assert_eq!(game.stats(blocker).power, -1);
    assert_eq!(game.stats(other).power, 0);

    let mut before_declaration = game.clone();
    enter_ruin(&mut before_declaration, Player::P0);
    declare_rakdos_attacker(&mut before_declaration, attacker);
    reject(&mut before_declaration, Action::Block { attacker, blocker });
    reject(
        &mut before_declaration,
        Action::Block {
            attacker,
            blocker: other,
        },
    );
    act(&mut before_declaration, Action::FinishBlockers);

    declare_rakdos_attacker(&mut game, attacker);
    act(&mut game, Action::Block { attacker, blocker });
    act(&mut game, Action::FinishBlockers);
    let declared = game.state.blocks.clone();
    assert_eq!(declared.len(), 1);
    enter_ruin(&mut game, Player::P0);
    assert_eq!(game.state.blocks, declared);
    assert!(game.state.attackers[0].blocked);
}

const SMALL_ATTACKS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureAttacksWithPowerAtMost(1),
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageAttackedPlayerOrPlaneswalker(1)],
    }],
    ..CardRules::EMPTY
};

fn order_rakdos_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

#[test]
fn signed_small_attack_triggers_use_each_exact_attackers_defender() {
    let observer_name = "Short Bow";
    let _fixture =
        fixture_rules::activate(&[(Card::from_name(observer_name).unwrap(), &SMALL_ATTACKS)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let source = put(&mut game, player, observer_name, Zone::Battlefield);
        let negative = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let zero = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let one = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let two = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        for (card, delta) in [(negative, -3), (zero, -2), (one, -1)] {
            game.state.objects[card as usize].growth.power = delta;
        }
        let walker = put(
            &mut game,
            opponent,
            "Ajani, Strength of the Pride",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 4);
        let defender = game.object_ref(walker);
        let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
        game.add_counter(battle, CounterKind::Defense, 5);
        let battle_defender = game.object_ref(battle);
        game.set_battle_protector(battle_defender, opponent);

        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: negative });
        act(
            &mut game,
            Action::AttackBattle {
                card: zero,
                defender: battle_defender,
            },
        );
        act(
            &mut game,
            Action::AttackPlaneswalker {
                card: one,
                defender,
            },
        );
        act(&mut game, Action::Attack { card: two });
        act(&mut game, Action::FinishAttackers);
        order_rakdos_triggers(&mut game);
        let mut attackers: Vec<_> = game
            .state
            .stack
            .iter()
            .map(|item| {
                assert_eq!(item.source.unwrap().id, source);
                assert!(item.targets.is_empty());
                item.event_object.as_ref().unwrap().object.card
            })
            .collect();
        attackers.sort_unstable();
        assert_eq!(attackers, [negative, zero, one]);

        game.add_counter(one, CounterKind::PlusOne, 2);
        game.move_object(negative, Zone::Exile);
        game.move_object(source, Zone::Exile);
        let mut returned_walker = game.clone();
        returned_walker.move_object(walker, Zone::Exile);
        returned_walker.move_object(walker, Zone::Battlefield);
        let loyalty = returned_walker.counter_count(walker, CounterKind::Loyalty);
        settle(&mut returned_walker);
        assert_eq!(
            returned_walker.counter_count(walker, CounterKind::Loyalty),
            loyalty
        );
        assert_eq!(returned_walker.state.players[opponent.index()].life, 19);

        settle(&mut game);
        assert_eq!(game.state.players[opponent.index()].life, 19);
        assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
        assert_eq!(game.counter_count(battle, CounterKind::Defense), 5);
    }
}

const BLOCKED_COMBATANT: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowCreaturesBlockingSource {
                power: -1,
                toughness: -1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageAttackedPlayerOrPlaneswalker(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlockedByCreature,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn blocked_source_triggers_once_and_keeps_exact_departing_blockers_and_defender() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &BLOCKED_COMBATANT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        opponent,
        "Ajani, Strength of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let defender = game.object_ref(walker);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: attacker,
            defender,
        },
    );
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            attacker,
            blocker: first,
        },
    );
    act(
        &mut game,
        Action::Block {
            attacker,
            blocker: second,
        },
    );
    act(&mut game, Action::FinishBlockers);
    order_rakdos_triggers(&mut game);
    let mut triggers = [0; 3];
    for item in &game.state.stack {
        let StackKind::TriggeredAbility { ability } = item.kind else {
            panic!("expected only combat triggers");
        };
        triggers[usize::from(ability)] += 1;
    }
    assert_eq!(triggers, [1, 1, 2]);

    let mut staying = game.clone();
    staying.remove_from_combat(second, staying.object_ref(second));
    settle(&mut staying);
    assert_eq!(staying.stats(first).power, 1);
    assert_eq!(staying.stats(second).power, 2);
    assert_eq!(staying.counter_count(walker, CounterKind::Loyalty), 3);

    let original = game.object_ref(second);
    game.move_object(attacker, Zone::Exile);
    game.move_object(second, Zone::Exile);
    game.move_object(second, Zone::Battlefield);
    assert_ne!(game.object_ref(second), original);
    settle(&mut game);
    assert_eq!(game.stats(first).power, 1);
    assert_eq!(game.stats(second).power, 2);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}

const DEFENDER_BLOCKERS: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 0, 1, 0, 0],
            ..ActivationCost::ZERO
        },
        program: &[Instruction::RequireBlockersWithKeywordsThisTurn {
            subject: Subject::Source,
            keywords: Keywords::DEFENDER,
        }],
        ..LIFE_ABILITY
    }],
    ..CardRules::EMPTY
};

#[test]
fn required_blocker_keyword_follows_effective_abilities_and_exact_attacker() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &DEFENDER_BLOCKERS)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let mountain = put(&mut game, player, "Mountain", Zone::Battlefield);
    let wall = put(&mut game, opponent, "Wall of Runes", Zone::Battlefield);
    let ordinary = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let attacker_ref = game.object_ref(attacker);
    let wall_ref = game.object_ref(wall);

    let mut already_blocked = game.clone();
    declare_rakdos_attacker(&mut already_blocked, attacker);
    act(
        &mut already_blocked,
        Action::Block {
            attacker,
            blocker: ordinary,
        },
    );
    act(&mut already_blocked, Action::FinishBlockers);
    act(&mut already_blocked, Action::TapMana { card: mountain });
    commit_fixture_activation(&mut already_blocked, attacker, 0);
    settle(&mut already_blocked);
    assert_eq!(already_blocked.state.blocks, [(ordinary, attacker)]);

    commit_fixture_activation(&mut game, attacker, 0);
    settle(&mut game);
    let rule = game.observe(opponent).blocker_keyword_requirements;
    assert_eq!(rule.len(), 1);
    assert_eq!(rule[0].attacker, attacker_ref);
    assert_eq!(rule[0].keywords, Keywords::DEFENDER);

    let mut returned = game.clone();
    returned.move_object(attacker, Zone::Exile);
    returned.move_object(attacker, Zone::Battlefield);
    let returned_attacker = returned.object_ref(attacker);
    returned.grant_keyword_effects(&[attacker], returned_attacker, Keywords::HASTE);
    declare_rakdos_attacker(&mut returned, attacker);
    act(
        &mut returned,
        Action::Block {
            attacker,
            blocker: ordinary,
        },
    );

    assert!(game.keywords(wall).contains(Keywords::DEFENDER));
    game.remove_abilities_exact(
        &[wall_ref, attacker_ref],
        attacker_ref,
        player,
        AnimationDuration::EndOfTurn,
    );
    game.grant_keyword_effects(&[ordinary], attacker_ref, Keywords::DEFENDER);
    declare_rakdos_attacker(&mut game, attacker);
    reject(
        &mut game,
        Action::Block {
            attacker,
            blocker: wall,
        },
    );
    reject(
        &mut game,
        Action::Block {
            attacker,
            blocker: second,
        },
    );
    let block = Action::Block {
        attacker,
        blocker: ordinary,
    };
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == block)
        .unwrap();
    let mut raw = game.clone();
    act(&mut raw, block);
    game.apply_index(opponent, game.revision(), index).unwrap();
    assert_eq!(game.snapshot(), raw.snapshot());
    game.restore(&checkpoint).unwrap();
    reject(
        &mut game,
        Action::Block {
            attacker,
            blocker: wall,
        },
    );
    game.finish_cleanup();
    assert!(
        game.observe(opponent)
            .blocker_keyword_requirements
            .is_empty()
    );
}

const CAPTIVE_ENTRY: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        enters_under_opponent_control: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn opponent_entry_replacement_uses_prospective_controller_for_spells_tokens_and_batches() {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};

    let name = "Deeproot Pilgrimage";
    let definition = Card::from_name(name).unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &CAPTIVE_ENTRY)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let enchantment = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, enchantment, None);
        assert_eq!(game.state.stack.last().unwrap().controller, player);
        settle(&mut game);
        let entered = game.object_view(enchantment);
        assert_eq!(entered.owner, player);
        assert_eq!(entered.controller, opponent);
        assert_eq!(entered.entry_controller_this_turn, Some(opponent));
        assert_eq!(game.state.players[player.index()].life, 20);
        assert_eq!(game.state.players[opponent.index()].life, 23);

        let raw = put(&mut game, player, name, Zone::Hand);
        game.move_object(raw, Zone::Battlefield);
        assert_eq!(game.object_view(raw).controller, opponent);

        game.stage_copy_creation(player, CopyRecipe::new(definition), 1);
        game.advance_entries();
        game.prepare_triggers();
        order_rakdos_triggers(&mut game);
        settle(&mut game);
        let token = game.controlled_token_ids(opponent).next().unwrap();
        assert_eq!(game.object_view(token).owner, player);
        assert_eq!(
            game.object_view(token).entry_controller_this_turn,
            Some(opponent)
        );

        game.move_object(enchantment, Zone::Exile);
        let another = put(&mut game, opponent, name, Zone::Graveyard);
        let mut from_exile = game.entry_move(enchantment, Zone::Battlefield, false);
        from_exile.controller = opponent;
        let mut from_graveyard = game.entry_move(another, Zone::Battlefield, false);
        from_graveyard.controller = player;
        let moves = vec![from_exile, from_graveyard];
        let goal = FundingGoal {
            actor: player,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        let world = FundingState::from_game(&game, &goal);
        assert!(world.after_entries(moves.clone(), &[], &mut |next| {
            let next = characteristic_query::CharacteristicQuery::in_world(next);
            assert_eq!(
                next.object_view(enchantment).entry_controller_this_turn,
                Some(player)
            );
            assert_eq!(
                next.object_view(another).entry_controller_this_turn,
                Some(opponent)
            );
            true
        }));
        game.stage_entries(moves, None);
        game.advance_entries();
        assert_eq!(game.object_view(enchantment).controller, player);
        assert_eq!(game.object_view(another).controller, opponent);
    }
}

#[test]
fn copied_opponent_entry_replacement_transfers_the_following_entry_choice() {
    let name = "Deeproot Pilgrimage";
    const CHOOSING: CardRules = CardRules {
        extras: &CardExtras {
            entry_choice: Some(EntryChoiceKind::Color),
            ..*CAPTIVE_ENTRY.extras
        },
        ..CAPTIVE_ENTRY
    };
    let _fixture = fixture_rules::activate(&[(Card::from_name(name).unwrap(), &CHOOSING)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let model = put(&mut game, player, name, Zone::Battlefield);
    let copy = put(&mut game, player, "Mirrormade", Zone::Hand);
    cast(&mut game, copy, None);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(player));
    let model = game.object_ref(model);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(model),
        },
    );
    assert_eq!(game.actor(), Some(opponent));
    assert_eq!(
        game.observe(opponent).entry_value.unwrap().object,
        game.object_ref(copy)
    );

    let choice = Action::ChooseEntryValue {
        value: EntryChoiceValue::Color(ChoiceColor::Red),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choice)
        .unwrap();
    let checkpoint = game.snapshot();
    let mut raw = game.clone();
    act(&mut raw, choice);
    game.apply_index(opponent, game.revision(), index).unwrap();
    settle(&mut raw);
    settle(&mut game);
    assert_eq!(game.snapshot(), raw.snapshot());
    assert_eq!(game.object_view(copy).controller, opponent);
    assert_eq!(game.object_view(copy).owner, player);
    assert_eq!(game.state.players[opponent.index()].life, 23);
    game.restore(&checkpoint).unwrap();
    assert_eq!(game.actor(), Some(opponent));
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Color(ChoiceColor::Blue),
        },
    );
    settle(&mut game);
    assert_eq!(
        game.object_view(copy).entry_choice,
        Some(EntryChoiceValue::Color(ChoiceColor::Blue))
    );
}

const COIN_DESTRUCTION: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::FlipCoinsDestroyCreaturesExceptSubtypes(&[
            "Demon", "Devil", "Imp",
        ])],
    }],
    ..CardRules::EMPTY
};
const GRAVEYARD_BATCH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureCardsEnterAnyGraveyard,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
    }],
    ..CardRules::EMPTY
};
const COIN_COPIES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::FilteredEntersYou(EntryPredicate::NontokenCreature),
            targets: TargetPlan::NONE,
            program: &[Instruction::FlipUntilLossCopyEnteringCreature { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileDelayedBattlefieldObjects],
        },
    ],
    ..CardRules::EMPTY
};

fn seed_coin_fixture(game: &mut Game, faces: &[bool]) {
    for _ in 0..128 {
        let mut stream = game.state.rng;
        if faces.iter().all(|&heads| (stream.below(2) == 1) == heads) {
            return;
        }
        game.state.rng.next();
    }
    panic!("expected fixture's short sequence of coin results");
}

#[test]
fn labeled_coin_faces_destroy_all_tails_in_one_batch_and_share_the_first_flip_replacement() {
    let name = "Archfiend of the Dross";
    let observer = "Short Bow";
    let _fixture = fixture_rules::activate(&[
        (Card::from_name(name).unwrap(), &COIN_DESTRUCTION),
        (Card::from_name(observer).unwrap(), &GRAVEYARD_BATCH),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let protected = put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    game.grant_keyword_effects(
        &[protected],
        game.object_ref(protected),
        Keywords::INDESTRUCTIBLE,
    );
    let heads = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let devil = put(&mut game, opponent, "Mayhem Devil", Zone::Battlefield);
    let changeling = put(&mut game, opponent, "Realmwalker", Zone::Battlefield);
    put(&mut game, player, observer, Zone::Battlefield);
    let source = put(&mut game, player, name, Zone::Hand);
    game.move_object(source, Zone::Battlefield);
    game.prepare_triggers();
    seed_coin_fixture(&mut game, &[false, false, false, true]);
    let mut forced = game.clone();
    put(
        &mut forced,
        player,
        "Edgar, King of Figaro",
        Zone::Battlefield,
    );
    let forced_rng = forced.state.rng;
    settle(&mut forced);
    assert_eq!(forced.state.rng, forced_rng);
    for creature in [own, foreign, protected, heads, devil, changeling, source] {
        assert!(forced.on_battlefield(creature));
    }

    act(&mut game, Action::Pass);
    let mut expected = game.state.rng;
    for _ in 0..4 {
        expected.below(2);
    }
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, Action::Pass);
    indexed
        .apply_index(opponent, indexed.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.rng, expected);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
    for creature in [protected, heads, devil, changeling, source] {
        assert!(game.on_battlefield(creature));
    }
    assert_eq!(game.state.stack.len(), 1, "one graveyard batch");
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 24);
}

#[test]
fn repeated_coin_wins_use_the_departing_entrant_blueprint_and_exile_exact_tokens() {
    let name = "Deeproot Pilgrimage";
    let _fixture = fixture_rules::activate(&[(Card::from_name(name).unwrap(), &COIN_COPIES)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let mirror = put(&mut game, player, name, Zone::Battlefield);
    let entrant = put(&mut game, player, "Bear Cub", Zone::Hand);
    game.move_object(entrant, Zone::Battlefield);
    game.prepare_triggers();
    let mut first_loss = game.clone();
    seed_coin_fixture(&mut first_loss, &[false]);
    let mut expected = first_loss.state.rng;
    expected.below(2);
    settle(&mut first_loss);
    assert_eq!(first_loss.state.rng, expected);
    assert_eq!(first_loss.controlled_token_ids(player).count(), 0);

    let blueprint = Card::from_name("Hill Giant").unwrap();
    let original = game.object_ref(entrant);
    game.apply_temporary_copy(
        original,
        CopyRecipe::new(blueprint),
        CopyDeadline::EndOfTurn,
    );
    game.move_object(entrant, Zone::Exile);
    game.move_object(mirror, Zone::Exile);
    game.move_object(entrant, Zone::Battlefield);
    assert_ne!(game.object_ref(entrant), original);
    seed_coin_fixture(&mut game, &[true, true, false]);
    let mut expected = game.state.rng;
    for _ in 0..3 {
        expected.below(2);
    }
    settle(&mut game);
    assert_eq!(game.state.rng, expected);
    let tokens: Vec<_> = game
        .controlled_token_ids(player)
        .map(|id| game.object_ref(id))
        .collect();
    assert_eq!(tokens.len(), 2);
    for token in &tokens {
        assert_eq!(game.object_view(token.card).card, blueprint);
        assert!(game.keywords(token.card).contains(Keywords::HASTE));
    }
    game.change_controller(tokens[0], opponent);
    game.finish_cleanup();
    for token in &tokens {
        assert!(game.keywords(token.card).contains(Keywords::HASTE));
    }
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    for token in tokens {
        assert!(!game.on_battlefield(token.card));
    }
    assert!(game.on_battlefield(entrant));
}

const LIBRARY_POWER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::RevealUntilCreatureSetSourceBaseUntilNextTurn { multiplier: 2 }],
    }],
    ..CardRules::EMPTY
};
const GRAVEYARD_SIZE: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Graveyard,
    relation: -1,
    kind: 1,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
});
const SIGNED_LIBRARY_STATS: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: GRAVEYARD_SIZE,
        multiplier: 1,
        offset: -3,
    }),
    toughness: Some(StatExpr {
        value: GRAVEYARD_SIZE,
        multiplier: 1,
        offset: 2,
    }),
};
const SIGNED_LIBRARY_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, SIGNED_LIBRARY_STATS)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(SIGNED_LIBRARY_STATS),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn library_creature_prefix_samples_signed_stats_and_randomizes_only_revealed_cards() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LIBRARY_POWER),
        (
            Card::from_name("Cruel Somnophage").unwrap(),
            &SIGNED_LIBRARY_CREATURE,
        ),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.add_counter(source, CounterKind::PlusOne, 1);
        put(&mut game, opponent, "Bear Cub", Zone::Graveyard);
        let unseen = put(&mut game, player, "Hill Giant", Zone::Library);
        let untouched = game.state.players[player.index()].library.clone();
        let hit = put(&mut game, player, "Cruel Somnophage", Zone::Library);
        let middle = put(&mut game, player, "Island", Zone::Library);
        let top = put(&mut game, player, "Shock", Zone::Library);

        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        act(&mut game, Action::Pass);
        let checkpoint = game.snapshot();
        let mut expected_rng = game.state.rng;
        let mut shuffled_prefix = [top, middle, hit];
        expected_rng.shuffle(&mut shuffled_prefix);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        act(&mut game, Action::Pass);
        indexed
            .apply_index(opponent, indexed.revision(), index)
            .unwrap();
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.state.rng, expected_rng);
        let library = &game.state.players[player.index()].library;
        let expected_prefix: Vec<_> = shuffled_prefix.into_iter().rev().collect();
        assert_eq!(&library[..3], expected_prefix.as_slice());
        assert_eq!(&library[3..], untouched.as_slice());
        assert_eq!(library.last(), Some(&unseen));
        for viewer in [player, opponent] {
            let view = game.observe(viewer);
            let reveals: Vec<_> = view.zone_reveals.iter().map(|row| row.card).collect();
            assert_eq!(
                reveals,
                [top, middle, hit].map(|id| game.object_view(id).card)
            );
            assert!(view.known_library_top[player.index()].is_none());
        }

        assert_eq!(
            game.stats(source),
            Stats {
                power: -3,
                toughness: 7
            }
        );
        game.finish_cleanup();
        game.change_controller(game.object_ref(source), opponent);
        game.state.active = opponent;
        game.begin_turn();
        assert_eq!(
            game.stats(source),
            Stats {
                power: -3,
                toughness: 7
            }
        );
        game.state.active = player;
        game.begin_turn();
        assert_eq!(
            game.stats(source),
            Stats {
                power: 2,
                toughness: 2
            }
        );
    }
}

#[test]
fn library_creature_prefix_handles_no_hit_empty_library_and_a_reentered_source() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &LIBRARY_POWER)]);
    let player = Player::P0;
    for empty in [false, true] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        if empty {
            let library: Vec<_> = game.state.players[player.index()]
                .library
                .iter()
                .copied()
                .collect();
            let events = game.move_objects_raw(&library, Zone::Exile);
            game.finish_zone_events(&events, &[]);
        }
        let original_rng = game.state.rng;
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(
            game.observe(player.other()).zone_reveals.len(),
            if empty { 0 } else { 8 }
        );
        assert_eq!(game.state.rng == original_rng, empty);
    }

    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let hit = put(&mut game, player, "Bear Cub", Zone::Library);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    let original = game.object_ref(source);
    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    assert_ne!(game.object_ref(source), original);
    settle(&mut game);
    assert_eq!(
        game.state.players[player.index()].library.first(),
        Some(&hit)
    );
    assert_eq!(
        game.stats(source),
        Stats {
            power: 1,
            toughness: 1
        }
    );
}
