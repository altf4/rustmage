//! Exact turn histories used by guards, cost reduction, and resolving effects.

use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::{
        ability_world::CharacteristicWorld,
        funding::{FundingGoal, FundingState},
        *,
    },
};

const SACRIFICE_DISCOUNT: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Fixed(2),
    turn: CostTurn::Any,
    guard: StepGuard::Expression {
        value: StatValue::ArtifactSacrificedThisTurn,
        minimum: Some(1),
        maximum: None,
    },
};

const OPPOSING_COLOR_ENTRY: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::OpponentCastSpellWithAnyColorThisTurn(&[
                ChoiceColor::Blue,
                ChoiceColor::Black,
            ]),
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
const ANOTHER_ENTRY_KEYWORD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::FIRST_STRIKE)
                .when(StatValue::OtherSubtypeEnteredThisTurn("Knight")),
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn an_entry_subtype_qualifier_excludes_only_the_current_incarnation() {
    let _rules = fixture_rules::activate(&[(
        Card::from_name("Knight of Grace").unwrap(),
        &ANOTHER_ENTRY_KEYWORD,
    )]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Knight of Grace", Zone::Hand);
    let other = put(&mut game, p, "Knight of Malice", Zone::Hand);
    let has_first_strike = |game: &Game| game.keywords(source).contains(Keywords::FIRST_STRIKE);

    cast(&mut game, source, None);
    settle(&mut game);
    assert!(!has_first_strike(&game));

    let mut returned = game.clone();
    returned.move_object(source, Zone::Hand);
    cast(&mut returned, source, None);
    settle(&mut returned);
    assert!(has_first_strike(&returned));

    cast(&mut game, other, None);
    settle(&mut game);
    assert!(has_first_strike(&game));
    game.move_object(other, Zone::Graveyard);
    assert!(has_first_strike(&game));
    game.change_controller(game.object_ref(source), p.other());
    assert!(!has_first_strike(&game));
    game.change_controller(game.object_ref(source), p);
    assert!(has_first_strike(&game));
}

#[test]
fn opponent_cast_color_history_uses_only_the_chosen_completed_spell_face() {
    let _rules = fixture_rules::activate(&[(
        Card::from_name("Cathar Commando").unwrap(),
        &OPPOSING_COLOR_ENTRY,
    )]);
    let active = Player::P0;
    let opponent = active.other();
    let mut game = scenario(active);
    let target = put(&mut game, active, "Hill Giant", Zone::Battlefield);
    let adventure = put(&mut game, active, "Frolicking Familiar", Zone::Hand);
    let entrant = put(&mut game, opponent, "Cathar Commando", Zone::Hand);

    act(&mut game, Action::AnnounceAdventure { card: adventure });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(adventure).zone, Zone::Exile);
    assert_eq!(
        game.state.players[active.index()]
            .turn_facts
            .cast_spell_colors,
        1 << ChoiceColor::Red.index(),
    );
    let mut red_only = game.clone();
    if red_only.actor() != Some(opponent) {
        act(&mut red_only, Action::Pass);
    }
    cast(&mut red_only, entrant, None);
    settle(&mut red_only);
    assert_eq!(
        red_only.state.players[opponent.index()].cards_drawn_this_turn,
        0
    );

    let blue = put(&mut game, active, "Unsummon", Zone::Hand);
    cast(&mut game, blue, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(blue).zone, Zone::Graveyard);
    if game.actor() != Some(opponent) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, entrant, None);
    settle(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        1
    );
}
const REDUCED_SPELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(1)]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SACRIFICE_DISCOUNT)],
    }],
    ..CardRules::EMPTY
};

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    targets: TargetPlan::NONE,
    program: &[Instruction::gain_life(1)],
    exhaust: false,
    cycling: false,
    sorcery: false,
    once_per_turn: false,
};
const SACRIFICE_GUARD: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::ArtifactSacrificedThisTurn,
            minimum: 1,
        },
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
const MILL_BOTH: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::mill(PlayerSet::Each, 1)]),
    ..CardRules::EMPTY
};
const EXILE_CREATURE_CARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::graveyard(
            1,
            TargetRelation::Any,
        ))),
        &[Instruction::EXILE],
    ),
    ..CardRules::EMPTY
};
const DEAL_DAMAGE: ActivatedAbility = ActivatedAbility {
    program: &[Instruction::AffectBattlefieldGroup {
        group: BattlefieldGroup::OPPOSING_CREATURES,
        predicates: &[],
        effect: BattlefieldGroupEffect::Damage {
            amount: AmountValue::Fixed(1),
            players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
            target_amount: 0,
            exile_if_dies: None,
        },
    }],
    ..ACTIVATION
};
const DAMAGE_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        DEAL_DAMAGE,
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            ..DEAL_DAMAGE
        },
    ],
    ..CardRules::EMPTY
};
const COPY_OWN_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_SPELL)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn stat(game: &Game, value: StatValue, source: CardId, owner: Player) -> i128 {
    game.stat_value(value, game.object_ref(source), owner)
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

const COMBAT_UPKEEP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::NoCombatDamageSinceLastOwnTurn,
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(3)],
    }],
    ..CardRules::EMPTY
};

fn begin_next_turn(game: &mut Game) {
    game.state.step = Step::End;
    game.give_priority();
    pass_pair(game);
}

fn deal_player_damage(game: &mut Game, dealer: CardId, recipient: Player, combat: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Player(recipient),
        amount: 1,
        preventable: true,
        combat,
    }]);
}

#[test]
fn upkeep_combat_history_excludes_the_previous_own_turn_and_rechecks_on_resolution() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &COMBAT_UPKEEP)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let dealer = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    // Combat damage redirected to the active player still belongs to that turn.
    deal_player_damage(&mut game, dealer, player, true);
    game.add_extra_turn(player, false);
    begin_next_turn(&mut game);
    assert_eq!((game.state.active, game.state.step), (player, Step::Upkeep));
    assert_eq!(game.state.stack.len(), 1);

    let start = game.snapshot();
    let mut prevented = game.clone();
    prevented.state.objects[dealer as usize].gained_keywords = Keywords::PREVENT_COMBAT_BY;
    deal_player_damage(&mut prevented, dealer, player, true);
    deal_player_damage(&mut prevented, dealer, player, false);
    settle(&mut prevented);
    assert_eq!(prevented.state.players[player.index()].life, 21);

    deal_player_damage(&mut game, dealer, player, true);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
    game.restore(&start).unwrap();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
}

#[test]
fn upkeep_combat_history_survives_opponent_extra_turns_and_skipped_own_turns() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &COMBAT_UPKEEP)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let dealer = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    begin_next_turn(&mut game);
    assert_eq!(game.state.active, opponent);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: dealer });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].life, 17);
    game.add_extra_turn(opponent, false);
    game.state.turn_skips.get_or_insert_default()[player.index()] = 1;
    for _ in 0..2 {
        begin_next_turn(&mut game);
        assert_eq!(game.state.active, opponent);
    }
    begin_next_turn(&mut game);
    assert_eq!((game.state.active, game.state.step), (player, Step::Upkeep));
    assert!(game.state.stack.is_empty());

    game.add_extra_turn(player, false);
    begin_next_turn(&mut game);
    assert_eq!(game.state.active, player);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
}

fn activate(game: &mut Game, id: CardId, slot: u16) {
    choose(game, |action| {
        matches!(
            action,
            Action::AnnounceActivate { card, ability, .. }
                | Action::Activate { card, ability, .. }
                | Action::BeginActivate { card, ability, .. }
            if *card == id && *ability == slot
        )
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn artifact_sacrifices_qualify_the_payer_even_when_the_destination_is_exile() {
    let reducer = card("Seize the Secrets");
    let guard = card("Soul-Guide Lantern");
    let _rules = fixture_rules::activate(&[(reducer, &REDUCED_SPELL), (guard, &SACRIFICE_GUARD)]);
    let blue = [0, 1, 0, 0, 0, 0];
    for (payer, replaced) in [(Player::P0, false), (Player::P1, true)] {
        let owner = payer.other();
        let mut root = scenario(payer);
        let spell = spawn(&mut root, payer, reducer, Zone::Hand);
        let observer = spawn(&mut root, payer, guard, Zone::Battlefield);
        root.state.players[payer.index()].mana = blue;
        if replaced {
            put(&mut root, owner, "Rest in Peace", Zone::Battlefield);
        }
        let treasure = Card::from_catalogue_id(5302);
        root.create_tokens(owner, treasure, 1, false);
        let token = root
            .controlled_token_ids(owner)
            .find(|&id| root.object_view(id).card == treasure)
            .unwrap();
        let object = root.object_ref(token);
        root.record_control(object, payer, None);

        let offers_spell = |game: &Game| {
            game.legal_actions().iter().any(|action| {
                matches!(
                    action,
                    Action::Cast { card, .. } | Action::AnnounceCast { card }
                    if *card == spell
                )
            })
        };
        let offers_guard = |game: &Game| {
            game.legal_actions().iter().any(|action| {
                matches!(
                    action,
                    Action::AnnounceActivate { card, .. }
                        | Action::Activate { card, .. }
                        | Action::BeginActivate { card, .. }
                    if *card == observer
                )
            })
        };
        assert!(
            !offers_spell(&root),
            "sacrifice cannot change locked spell costs"
        );
        assert!(!offers_guard(&root));
        let saved = root.snapshot();
        let goal = FundingGoal {
            actor: payer,
            required: blue,
            generic: 0,
            reserve: None,
            source: None,
        };
        let world = FundingState::from_game(&root, &goal);
        assert!(
            world.cost_departures(&[object], Zone::Graveyard, &mut |projected| {
                let history = projected.zone_change_turn_history();
                assert_eq!(history.artifact_permanent_arrivals, u64::from(!replaced));
                assert!(history.artifact_sacrifices[payer.index()]);
                assert!(!history.artifact_sacrifices[owner.index()]);
                assert_eq!(
                    projected.value(StatValue::ArtifactSacrificedThisTurn, observer),
                    1,
                );
                true
            })
        );
        assert_eq!(root.snapshot(), saved);

        let sacrifice = Action::ActivateMana {
            card: token,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: blue,
        };
        let index = root
            .legal_actions()
            .iter()
            .position(|action| *action == sacrifice)
            .unwrap();
        let revision = root.revision();
        let mut raw = root.clone();
        let mut indexed = root.clone();
        drop(root);
        act(&mut raw, sacrifice);
        indexed.apply_index(payer, revision, index).unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(
            stat(&raw, StatValue::ArtifactSacrificedThisTurn, observer, payer),
            1
        );
        assert_eq!(
            stat(&raw, StatValue::ArtifactSacrificedThisTurn, observer, owner),
            0
        );
        assert_eq!(
            stat(
                &raw,
                StatValue::ArtifactsPutIntoGraveyardsFromBattlefieldThisTurn,
                observer,
                payer
            ),
            i128::from(!replaced)
        );
        assert!(offers_spell(&raw));
        assert!(offers_guard(&raw));
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.snapshot(), saved);
        assert!(!offers_spell(&indexed));
        assert!(!offers_guard(&indexed));

        cast(&mut raw, spell, None);
        if matches!(raw.state.pending, Pending::ManaLotSpend { .. }) {
            choose(&mut raw, |action| {
                matches!(action, Action::ChooseManaLotSpend { .. })
            });
        }
        settle(&mut raw);
        activate(&mut raw, observer, 0);
        settle(&mut raw);
        assert_eq!(raw.state.players[payer.index()].life, 22);
        raw.begin_turn();
        assert_eq!(
            stat(&raw, StatValue::ArtifactSacrificedThisTurn, observer, payer),
            0
        );
        assert_eq!(
            stat(
                &raw,
                StatValue::ArtifactsPutIntoGraveyardsFromBattlefieldThisTurn,
                observer,
                payer
            ),
            0
        );
    }
}

#[test]
fn sacrifice_counts_follow_the_payer_and_last_known_subtypes_through_replacements() {
    const CLUES: StatValue = StatValue::CluesSacrificedThisTurn;
    const THRESHOLD: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            guard: ActivationGuard::at_least(CLUES, 3),
            ..ACTIVATION
        }],
        ..CardRules::EMPTY
    };
    let guard = card("Soul-Guide Lantern");
    let _rules = fixture_rules::activate(&[(guard, &THRESHOLD)]);
    for payer in [Player::P0, Player::P1] {
        let owner = payer.other();
        let mut root = scenario(payer);
        let unrelated = put(&mut root, payer, "Gingerbrute", Zone::Battlefield);
        let first = put(&mut root, payer, "Rope", Zone::Battlefield);
        let opposing = put(&mut root, owner, "Candy Trail", Zone::Battlefield);
        let lost = put(&mut root, payer, "Rope", Zone::Battlefield);
        root.move_object(lost, Zone::Graveyard);
        root.sacrifice_batch(&[(payer, unrelated), (payer, first), (owner, opposing)]);
        let token = Card::from_catalogue_id(5296);
        root.create_tokens(payer, token, 1, false);
        let clue = root.controlled_token_ids(payer).next().unwrap();
        activate(&mut root, clue, 0);
        settle(&mut root);

        let observer = spawn(&mut root, payer, guard, Zone::Battlefield);
        let final_clue = put(&mut root, owner, "Rope", Zone::Battlefield);
        root.record_control(root.object_ref(final_clue), payer, None);
        root.add_counter(final_clue, CounterKind::Finality, 1);
        let can_activate = |game: &Game| {
            game.legal_actions().iter().any(|action| {
                matches!(action,
                Action::Activate { card, .. } | Action::AnnounceActivate { card, .. }
                | Action::BeginActivate { card, .. } if *card == observer)
            })
        };
        let count = |game: &Game, p| stat(game, CLUES, observer, p);
        assert_eq!([count(&root, payer), count(&root, owner)], [2, 1]);
        assert!(!can_activate(&root));
        let saved = root.snapshot();
        let goal = FundingGoal {
            actor: payer,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        let world = FundingState::from_game(&root, &goal);
        for (requested, expected) in [(Zone::Exile, 2), (Zone::Graveyard, 3)] {
            assert!(world.cost_departures(
                &[root.object_ref(final_clue)],
                requested,
                &mut |next| {
                    assert_eq!(next.value(CLUES, observer), expected);
                    true
                }
            ));
        }
        assert_eq!(root.snapshot(), saved);
        let action = Action::AnnounceActivate {
            card: final_clue,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let index = root
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut raw = root.clone();
        let mut indexed = root.clone();
        drop(root);
        act(&mut raw, action);
        indexed
            .apply_index(payer, indexed.revision(), index)
            .unwrap();
        for game in [&mut raw, &mut indexed] {
            pay(game);
            settle(game);
        }
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(raw.object_view(final_clue).zone, Zone::Exile);
        assert_eq!([count(&raw, payer), count(&raw, owner)], [3, 1]);
        assert!(can_activate(&raw));
        activate(&mut raw, observer, 0);
        settle(&mut raw);
        assert_eq!(raw.state.players[payer.index()].life, 21);
        indexed.restore(&saved).unwrap();
        assert!(!can_activate(&indexed));
        assert_eq!(count(&indexed, payer), 2);
        raw.begin_turn();
        assert_eq!([count(&raw, payer), count(&raw, owner)], [0, 0]);
    }
}

#[test]
fn projected_sacrifice_mana_preserves_all_cost_history_for_the_next_choice() {
    const BLUE: Mana = [0, 1, 0, 0, 0, 0];
    const FUEL: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(BLUE))],
            ..ACTIVATION
        }],
        ..CardRules::EMPTY
    };
    let fuel = card("Candy Trail");
    let _scope = fixture_rules::activate(&[(fuel, &FUEL)]);
    for replaced in [false, true] {
        let actor = Player::P0;
        let mut root = scenario(actor);
        root.state.players[actor.index()].mana = [0; 6];
        let source = spawn(&mut root, actor, fuel, Zone::Battlefield);
        let observer = put(&mut root, actor, "Goblin Blast-Runner", Zone::Battlefield);
        let graveyard = put(&mut root, actor, "Island", Zone::Graveyard);
        if replaced {
            root.add_counter(source, CounterKind::Finality, 1);
        }
        let action = Action::ActivateMana {
            card: source,
            ability: 0,
            production: BLUE,
            counter_payment: Counters::default(),
            payment: [0; 6],
        };
        let goal = FundingGoal {
            actor,
            required: BLUE,
            generic: 0,
            reserve: None,
            source: None,
        };
        let world = FundingState::from_game(&root, &goal);
        let step = world
            .moves(&goal)
            .into_iter()
            .find(|step| world.action(step) == action)
            .unwrap();
        let fields = [
            StatValue::PermanentsSacrificedThisTurn,
            StatValue::FoodSacrificedThisTurn,
            StatValue::CluesSacrificedThisTurn,
            StatValue::ArtifactSacrificedThisTurn,
            StatValue::ArtifactsPutIntoGraveyardsFromBattlefieldThisTurn,
        ];
        let expected = [1, 1, 1, 1, i128::from(!replaced)];
        assert!(world.visit_applied(&step, &mut |next| {
            assert_eq!(fields.map(|field| next.value(field, observer)), expected);
            let query = characteristic_query::CharacteristicQuery::in_world(next);
            assert_eq!(fields.map(|field| query.value(field, observer)), expected);
            assert_eq!(query.stats(observer).power, 3);
            assert!(query.keywords(observer).contains(Keywords::MENACE));
            true
        }));
        assert!(
            world.cost_departures(&[root.object_ref(graveyard)], Zone::Exile, &mut |next| {
                let query = characteristic_query::CharacteristicQuery::in_world(next);
                assert_eq!(
                    query.value(StatValue::CardsLeftGraveyardThisTurn, observer),
                    1
                );
                assert_eq!(
                    query.value(StatValue::PermanentsSacrificedThisTurn, observer),
                    0
                );
                true
            })
        );
        assert_eq!(stats(&root, observer), (1, 2));
        assert_eq!(fields.map(|field| world.value(field, observer)), [0; 5]);
        act(&mut root, action);
        assert_eq!(stats(&root, observer), (3, 2));
        assert!(root.keywords(observer).contains(Keywords::MENACE));
        assert_eq!(
            fields.map(|field| stat(&root, field, observer, actor)),
            expected
        );
    }
}

#[test]
fn actual_sacrifices_enable_history_guarded_mana_at_the_next_check() {
    const BLUE: Mana = [0, 1, 0, 0, 0, 0];
    const TWO_COLORLESS: Mana = [0, 0, 0, 0, 0, 2];
    const fn guarded_mana(value: StatValue) -> ActivatedAbility {
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::StatAtLeast { value, minimum: 1 },
            program: &[Instruction::AddMana(ManaProduction::Fixed(TWO_COLORLESS))],
            ..ACTIVATION
        }
    }
    const ARTIFACT_GUARD: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[guarded_mana(StatValue::ArtifactSacrificedThisTurn)],
        ..CardRules::EMPTY
    };
    const CREATURE_GUARD: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[guarded_mana(
            StatValue::OwnCreatureCardsPutIntoGraveyardThisTurn,
        )],
        ..CardRules::EMPTY
    };
    const SACRIFICE_CREATURE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(BLUE))],
            ..ACTIVATION
        }],
        ..CardRules::EMPTY
    };
    let guarded = card("Soul-Guide Lantern");
    let creature = card("Grizzly Bears");
    let player = Player::P0;
    for (treasure, rules) in [(true, &ARTIFACT_GUARD), (false, &CREATURE_GUARD)] {
        let _rules = fixture_rules::activate(&[(guarded, rules), (creature, &SACRIFICE_CREATURE)]);
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let producer = spawn(&mut game, player, guarded, Zone::Battlefield);
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        let announce = Action::AnnounceCast { card: spell };
        let mana = |card, production| Action::ActivateMana {
            card,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production,
        };
        reject(&mut game, announce.clone());
        let fuel = if treasure {
            game.create_tokens(player, Card::from_catalogue_id(5302), 1, false);
            game.controlled_token_ids(player).next().unwrap()
        } else {
            spawn(&mut game, player, creature, Zone::Battlefield)
        };
        reject(&mut game, mana(producer, TWO_COLORLESS));

        reject(&mut game, announce.clone());
        act(&mut game, mana(fuel, BLUE));
        act(&mut game, announce);
        act(&mut game, mana(producer, TWO_COLORLESS));
        pay(&mut game);
        for _ in 0..2 {
            if !matches!(game.state.pending, Pending::ManaLotSpend { .. }) {
                break;
            }
            choose(&mut game, |action| {
                matches!(action, Action::ChooseManaLotSpend { .. })
            });
        }
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    }
}

#[test]
fn creature_card_arrivals_follow_the_destination_and_remain_after_departure() {
    let _rules = fixture_rules::activate(&[
        (card("Think Twice"), &MILL_BOTH),
        (card("Opt"), &EXILE_CREATURE_CARD),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let opposing = put(&mut game, opponent, "Hill Giant", Zone::Library);
    let mill = put(&mut game, player, "Think Twice", Zone::Hand);
    let exile = put(&mut game, player, "Opt", Zone::Hand);
    let vehicle = put(
        &mut game,
        player,
        "Unidentified Hovership",
        Zone::Battlefield,
    );
    let pilot = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let murder = put(&mut game, player, "Murder", Zone::Hand);

    cast(&mut game, mill, None);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);
    assert_eq!(
        stat(
            &game,
            StatValue::OwnCreatureCardsPutIntoGraveyardThisTurn,
            mill,
            player
        ),
        1
    );
    assert_eq!(
        stat(
            &game,
            StatValue::CreatureCardsPutIntoGraveyardsThisTurn,
            mill,
            player
        ),
        2
    );
    cast(&mut game, exile, Some(Target::Card(opposing)));
    settle(&mut game);
    assert_eq!(game.object_view(opposing).zone, Zone::Exile);
    assert_eq!(
        stat(
            &game,
            StatValue::CreatureCardsPutIntoGraveyardsThisTurn,
            mill,
            player
        ),
        2
    );

    activate(&mut game, vehicle, 0);
    let object = game.object_ref(pilot);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.is_creature(vehicle));
    cast(&mut game, murder, Some(Target::Card(vehicle)));
    settle(&mut game);
    assert_eq!(game.object_view(vehicle).zone, Zone::Graveyard);
    assert!(!game.is_creature(vehicle));
    assert_eq!(
        stat(
            &game,
            StatValue::CreatureCardsPutIntoGraveyardsThisTurn,
            mill,
            player
        ),
        2
    );
    assert_eq!(
        stat(
            &game,
            StatValue::ArtifactsPutIntoGraveyardsFromBattlefieldThisTurn,
            mill,
            player
        ),
        1
    );
    assert_eq!(
        stat(&game, StatValue::ArtifactSacrificedThisTurn, mill, player),
        0
    );

    game.begin_turn();
    assert_eq!(
        stat(
            &game,
            StatValue::CreatureCardsPutIntoGraveyardsThisTurn,
            mill,
            player
        ),
        0
    );
}

#[test]
fn meld_graveyard_history_counts_each_physical_front_after_one_permanent_dies() {
    let player = Player::P0;
    let mut game = scenario(player);
    let vanille = put(
        &mut game,
        player,
        "Vanille, Cheerful l'Cie",
        Zone::Battlefield,
    );
    let fang = put(&mut game, player, "Fang, Fearless l'Cie", Zone::Battlefield);
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    pass_pair(&mut game);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    let object = game.object_ref(fang);
    act(&mut game, Action::ChooseEffectObject { object });
    settle(&mut game);
    let melded = game.observe(player).melded_permanents[0].object;
    assert_eq!(melded.card, vanille);
    let goal = FundingGoal {
        actor: player,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let world = FundingState::from_game(&game, &goal);
    assert!(
        world.cost_departures(&[melded], Zone::Graveyard, &mut |next| {
            assert_eq!(
                next.zone_change_turn_history().creature_card_arrivals[player.index()],
                2
            );
            true
        })
    );
    let murder = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(melded.card)));
    pass_pair(&mut game);
    choose(&mut game, |action| {
        matches!(action, Action::ChooseMeldOrder { .. })
    });
    assert_eq!(game.object_view(vanille).zone, Zone::Graveyard);
    assert_eq!(game.object_view(fang).zone, Zone::Graveyard);
    assert_eq!(
        stat(
            &game,
            StatValue::OwnCreatureCardsPutIntoGraveyardThisTurn,
            murder,
            player
        ),
        2
    );
}

#[test]
fn damage_history_deduplicates_sources_and_uses_event_control_and_departure_lki() {
    let _rules = fixture_rules::activate(&[(card("Hill Giant"), &DAMAGE_SOURCE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let pinger = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let victim = put(&mut game, opponent, "Gigantosaurus", Zone::Battlefield);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    game.add_counter(victim, CounterKind::Shield, 1);
    cast(&mut game, shock, Some(Target::Card(victim)));
    pass_pair(&mut game);
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::ChooseReplacement { .. }))
    {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseReplacement { .. })
        });
    }
    settle(&mut game);
    assert_eq!(
        stat(
            &game,
            StatValue::DistinctControlledDamageSourcesThisTurn,
            pinger,
            player
        ),
        0
    );

    for _ in 0..2 {
        activate(&mut game, pinger, 0);
        settle(&mut game);
    }
    assert_eq!(game.object_view(victim).damage, 2);
    assert_eq!(
        stat(
            &game,
            StatValue::DistinctControlledDamageSourcesThisTurn,
            pinger,
            player
        ),
        1
    );

    game.record_control(game.object_ref(pinger), opponent, None);
    act(&mut game, Action::Pass);
    activate(&mut game, pinger, 0);
    settle(&mut game);
    act(&mut game, Action::Pass);
    activate(&mut game, pinger, 1);
    settle(&mut game);
    assert_eq!(game.object_view(pinger).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 18);
    for controller in [player, opponent] {
        assert_eq!(
            stat(
                &game,
                StatValue::DistinctControlledDamageSourcesThisTurn,
                pinger,
                controller
            ),
            1
        );
    }
    game.begin_turn();
    assert_eq!(
        stat(
            &game,
            StatValue::DistinctControlledDamageSourcesThisTurn,
            pinger,
            player
        ),
        0
    );
}

#[test]
fn a_damaging_spell_and_its_copy_are_distinct_sources() {
    let _rules = fixture_rules::activate(&[(card("Opt"), &COPY_OWN_SPELL)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let copy = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(player.other())));
    cast(&mut game, copy, Some(Target::Spell(shock)));
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 16);
    assert_eq!(
        stat(
            &game,
            StatValue::DistinctControlledDamageSourcesThisTurn,
            shock,
            player
        ),
        2
    );
}

fn declare(game: &mut Game, player: Player, cards: &[CardId]) {
    game.state.active = player;
    game.state.priority = player;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    game.state.attack_declared = false;
    game.state.attackers.clear();
    game.state.selected_attackers.clear();
    for &card in cards {
        game.state.objects[card as usize].tapped = false;
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    settle(game);
}

#[test]
fn distinct_attacker_history_counts_actual_declarations_and_retains_departures() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let mobilizer = put(&mut game, player, "Voice of Victory", Zone::Battlefield);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    declare(&mut game, player, &[mobilizer]);
    assert_eq!(game.controlled_token_ids(player).count(), 2);
    assert_eq!(
        stat(
            &game,
            StatValue::DistinctDeclaredAttackersThisTurn,
            mobilizer,
            player
        ),
        1
    );

    declare(&mut game, player, &[mobilizer, first]);
    assert_eq!(
        stat(
            &game,
            StatValue::DistinctDeclaredAttackersThisTurn,
            mobilizer,
            player
        ),
        2
    );
    declare(&mut game, opponent, &[second]);
    assert_eq!(
        stat(
            &game,
            StatValue::DistinctDeclaredAttackersThisTurn,
            mobilizer,
            player
        ),
        3
    );
    let departed = game.object_ref(first);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    game.state.players[opponent.index()].mana = [8; 6];
    cast(&mut game, shock, Some(Target::Card(first)));
    settle(&mut game);
    assert_ne!(game.object_ref(first), departed);
    assert_eq!(
        stat(
            &game,
            StatValue::DistinctDeclaredAttackersThisTurn,
            mobilizer,
            player
        ),
        3
    );
}
