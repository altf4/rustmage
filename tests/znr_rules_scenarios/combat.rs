use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const INSERT_COMBAT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AdditionalCombatAfterCurrentMainWithTrigger { ability: 0 }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::UntapPlayerCreatures(PlayerSet::Controller)],
    }],
    ..CardRules::EMPTY
};

const INSERT_PAIR: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CombatAndMainAfterCurrentMain(1)],
    ),
    ..CardRules::EMPTY
};

const ATTACKED_PLAYERS_LOSE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Expression {
                value: StatValue::ControllerLifeAboveStarting { minimum: 15 },
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseGame(PlayerSet::PlayersAttackedBySource)],
    }],
    ..CardRules::EMPTY
};

const COMBAT_LIFE: CardRules = CardRules {
    effect: Effect::Creature(2, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                qualification: DamageQualification::Any,
            },
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeForDamageEventPlayers],
    }],
    ..CardRules::EMPTY
};

const LIFE_DIFFERENCE: StatExpr = StatExpr {
    value: StatValue::HighestLifeTotal,
    multiplier: -1,
    offset: 20,
};
const LIFE_SIZE: DynamicStats = DynamicStats {
    power: Some(LIFE_DIFFERENCE),
    toughness: Some(LIFE_DIFFERENCE),
};
const LIFE_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, LIFE_SIZE)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(LIFE_SIZE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const ATTACK_BONUS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledCreatureRecipientScaling {
            value: StatValue::SourceAttackDeclarationsThisTurn,
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};

fn pass_combat_choice(game: &mut Game) {
    match game.state.pending {
        Pending::Priority => act(game, Action::Pass),
        Pending::Attackers => act(game, Action::FinishAttackers),
        Pending::Blockers => act(game, Action::FinishBlockers),
        Pending::OrderTriggers { .. } => {
            choose(game, |action| matches!(action, Action::PutTrigger { .. }))
        }
        Pending::Damage => {
            let range = game.damage_assignment_range().unwrap();
            act(
                game,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        }
        _ => panic!("unexpected combat fixture choice {:?}", game.state.pending),
    }
}

fn reach_combat_step(game: &mut Game, step: Step) {
    for _ in 0..96 {
        if game.state.step == step
            && (step != Step::Attackers || game.state.pending == Pending::Attackers)
        {
            return;
        }
        pass_combat_choice(game);
    }
    panic!("did not reach {step:?}");
}

fn schedule_spell(game: &mut Game, player: Player, card: Card) -> CardId {
    let source = spawn(game, player, card, Zone::Hand);
    cast(game, source, None);
    settle(game);
    source
}

fn declare_attacker(game: &mut Game, attacker: CardId) {
    reach_combat_step(game, Step::Attackers);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
}

#[test]
fn inserted_combat_triggers_only_fire_at_the_matching_boundary() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &INSERT_COMBAT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.state.objects[attacker as usize].tapped = true;
        let first = schedule_spell(&mut game, player, Card::Divination);
        let second = schedule_spell(&mut game, player, Card::Divination);
        let recorded = game.observe(player).scheduled_combat_triggers.unwrap();
        assert_eq!(recorded.len(), 2);
        assert_eq!(recorded[0].trigger.source().unwrap().id, first);
        assert_eq!(recorded[1].trigger.source().unwrap().id, second);
        reach_combat_step(&mut game, Step::BeginCombat);
        assert_eq!(
            game.state.stack.last().unwrap().source().unwrap().id,
            second
        );

        let actor = game.actor().unwrap();
        let checkpoint = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(actor, game.revision(), index).unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(indexed.snapshot(), game.snapshot());
        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, Action::Pass);
        assert_eq!(indexed.snapshot(), game.snapshot());
        settle(&mut game);
        assert!(!game.object_view(attacker).tapped);

        declare_attacker(&mut game, attacker);
        reach_combat_step(&mut game, Step::BeginCombat);
        assert_eq!(game.state.stack.last().unwrap().source().unwrap().id, first);
        settle(&mut game);
        assert!(!game.object_view(attacker).tapped);

        declare_attacker(&mut game, attacker);
        reach_combat_step(&mut game, Step::BeginCombat);
        assert!(game.state.stack.is_empty());
        assert!(game.object_view(attacker).tapped);
        assert!(game.observe(player).scheduled_combat_triggers.is_none());
    }
}

#[test]
fn inserting_a_combat_main_pair_preserves_the_older_delayed_trigger() {
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &INSERT_COMBAT),
        (Card::Shock, &INSERT_PAIR),
    ]);
    let mut game = scenario(Player::P0);
    let delayed = schedule_spell(&mut game, Player::P0, Card::Divination);
    schedule_spell(&mut game, Player::P0, Card::Shock);
    let row = game.observe(Player::P0).scheduled_combat_triggers.unwrap();
    assert_eq!(row[0].position, ScheduledCombatPosition::Inserted(1));
    reach_combat_step(&mut game, Step::BeginCombat);
    assert!(game.state.stack.is_empty());
    reach_combat_step(&mut game, Step::Main2);
    reach_combat_step(&mut game, Step::BeginCombat);
    assert_eq!(
        game.state.stack.last().unwrap().source().unwrap().id,
        delayed
    );
    settle(&mut game);
    reach_combat_step(&mut game, Step::Attackers);
    reach_combat_step(&mut game, Step::BeginCombat);
    assert!(game.state.stack.is_empty());
    assert!(game.observe(Player::P0).scheduled_combat_triggers.is_none());
}

#[test]
fn per_creature_power_counts_exact_declarations_including_earlier_combats() {
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &INSERT_COMBAT),
        (Card::HillGiant, &ATTACK_BONUS),
    ]);
    let mut game = scenario(Player::P0);
    schedule_spell(&mut game, Player::P0, Card::Divination);
    let attacker = put(&mut game, Player::P0, "Serra Angel", Zone::Battlefield);
    let idle = put(&mut game, Player::P0, "Bear Cub", Zone::Battlefield);
    declare_attacker(&mut game, attacker);
    put(&mut game, Player::P0, "Hill Giant", Zone::Battlefield);
    assert_eq!(game.object_view(attacker).power, 5);
    assert_eq!(game.object_view(idle).power, 2);
    reach_combat_step(&mut game, Step::Attackers);
    act(&mut game, Action::Attack { card: attacker });
    assert_eq!(game.object_view(attacker).power, 5);
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.object_view(attacker).power, 6);
    let before_blink = game.snapshot();
    game.move_object(attacker, Zone::Exile);
    game.move_object(attacker, Zone::Battlefield);
    assert_eq!(game.object_view(attacker).power, 4);
    game.restore(&before_blink).unwrap();
    assert_eq!(game.object_view(attacker).power, 6);
}

#[test]
fn attacked_player_selection_excludes_a_planeswalkers_controller() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ATTACKED_PLAYERS_LOSE)]);
    for (attacking_a_player, life) in [(false, 35), (true, 34), (true, 35)] {
        let mut game = scenario(Player::P0);
        game.state.players[Player::P0.index()].life = life;
        let attacker = put(&mut game, Player::P0, "Hill Giant", Zone::Battlefield);
        let defender = put(
            &mut game,
            Player::P1,
            "Liliana, Dreadhorde General",
            Zone::Battlefield,
        );
        game.add_counter(defender, CounterKind::Loyalty, 6);
        reach_combat_step(&mut game, Step::Attackers);
        let action = if attacking_a_player {
            Action::Attack { card: attacker }
        } else {
            Action::AttackPlaneswalker {
                card: attacker,
                defender: game.object_ref(defender),
            }
        };
        act(&mut game, action);
        act(&mut game, Action::FinishAttackers);
        reach_combat_step(&mut game, Step::End);
        settle(&mut game);
        assert_eq!(
            game.outcome(),
            (attacking_a_player && life == 35).then_some(Outcome::Winner(Player::P0))
        );
    }
}

#[test]
fn life_gain_keeps_combat_hits_separate_and_combines_duplicate_recipients() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COMBAT_LIFE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let damage = |game: &Game, dealer, recipient, amount, combat| DamageEvent {
        preventable: true,
        source: game.damage_source(dealer),
        target: Target::Player(recipient),
        amount,
        combat,
    };

    let mut noncombat = game.clone();
    noncombat.apply_damage_batch(&[damage(&game, first, player.other(), 2, false)]);
    assert!(noncombat.state.pending_triggers.is_empty());

    let batch = [
        damage(&game, first, player.other(), 2, true),
        damage(&game, second, player.other(), 3, true),
        damage(&game, second, player, 4, true),
    ];
    game.apply_damage_batch(&batch);
    assert_eq!(game.state.pending_triggers.len(), 3);
    game.give_priority();
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    let you = &game.state.players[player.index()];
    assert_eq!(you.life, 29);
    assert_eq!(you.life_gain_events_this_turn, 3);
    let opponent = &game.state.players[player.other().index()];
    assert_eq!(opponent.life, 20);
    assert_eq!(opponent.life_gain_events_this_turn, 2);
}

#[test]
fn life_based_characteristics_use_the_signed_highest_life_of_either_player() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LIFE_CREATURE)]);
    let mut game = scenario(Player::P0);
    let source = put(&mut game, Player::P0, "Hill Giant", Zone::Hand);
    let sizes = [([10, 35], -15), ([15, 11], 5), ([-7, -3], 23)];
    for (life, size) in sizes {
        for (player, life) in game.state.players.iter_mut().zip(life) {
            player.life = life;
        }
        let view = game.object_view(source);
        assert_eq!((view.power, view.toughness), (size, size));
    }
}

const WARRIOR: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::IntrinsicCreatureSubtypes(&[
            "Warrior",
        ])],
    }],
    ..CardRules::EMPTY
};

const ATTACK_OBSERVER: CardRules = CardRules {
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksWithOtherSubtype("Warrior"),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::AttackPlayerWithEquippedCreatures,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
        },
    ],
    ..WARRIOR
};

const ALL_BLOCKERS: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::RequireAllBlockersForTargets { group: 0 }],
    ),
    ..CardRules::EMPTY
};

const BLOCKER_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::BlockedThisTurn,
        }),
        &[Instruction::Damage(4)],
    ),
    ..CardRules::EMPTY
};

const COWARD_RULE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SubtypeCannotBeBlockedBySubtype {
            attacker: "Warrior",
            blocker: "Coward",
        }],
    }],
    ..CardRules::EMPTY
};

const CHANGE_TO_COWARD: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ChangeCreatureTypesUntilEndTurn {
            subject: Subject::Targets,
            types: &["Coward"],
            additional: false,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn warrior_companions_and_equipped_player_attackers_use_distinct_cohorts() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &ATTACK_OBSERVER),
        (Card::GrizzlyBears, &WARRIOR),
    ]);
    let p = Player::P0;
    for (other_warrior, player_attack) in [(false, true), (true, true), (true, false)] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
        let other = put(
            &mut game,
            p,
            if other_warrior {
                "Grizzly Bears"
            } else {
                "Bear Cub"
            },
            Zone::Battlefield,
        );
        let walker = put(
            &mut game,
            p.other(),
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 5);
        for bearer in [source, other] {
            let gear = put(&mut game, p.other(), "Swiftfoot Boots", Zone::Battlefield);
            assert!(game.attach_equipment(game.object_ref(gear), game.object_ref(bearer)));
        }
        reach_combat_step(&mut game, Step::Attackers);
        for card in [source, other] {
            let action = if player_attack {
                Action::Attack { card }
            } else {
                Action::AttackPlaneswalker {
                    card,
                    defender: game.object_ref(walker),
                }
            };
            act(&mut game, action);
        }
        act(&mut game, Action::FinishAttackers);
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            pass_combat_choice(&mut game);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[p.index()].life,
            20 + i128::from(other_warrior) + 3 * i128::from(player_attack)
        );
    }
}

#[test]
fn all_eligible_blockers_must_block_and_only_committed_blocker_incarnations_are_targets() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &ALL_BLOCKERS), (Card::Shock, &BLOCKER_DAMAGE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let attacker = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let other = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let first = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    let second = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    let tapped = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    game.state.objects[tapped as usize].tapped = true;
    let spell = spawn(&mut game, p, opt, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(attacker)));
    settle(&mut game);
    assert_eq!(
        game.observe(p).all_blockers_required,
        [game.object_ref(attacker)]
    );
    reach_combat_step(&mut game, Step::Attackers);
    for card in [attacker, other] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    reach_combat_step(&mut game, Step::Blockers);
    reject(&mut game, Action::FinishBlockers);
    reject(
        &mut game,
        Action::Block {
            blocker: first,
            attacker: other,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: first,
            attacker,
        },
    );
    assert!(!game.permanent_blocked_this_turn(game.object_ref(first)));
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            blocker: second,
            attacker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert!(game.permanent_blocked_this_turn(game.object_ref(first)));
    assert!(game.permanent_blocked_this_turn(game.object_ref(second)));
    assert!(!game.permanent_blocked_this_turn(game.object_ref(tapped)));

    game.move_object(first, Zone::Exile);
    game.move_object(first, Zone::Battlefield);
    assert!(!game.permanent_blocked_this_turn(game.object_ref(first)));
    let blast = spawn(&mut game, p, Card::Shock, Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    act(&mut game, Action::AnnounceCast { card: blast });
    for stale in [first, tapped] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(stale),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(second),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
}

#[test]
fn the_global_subtype_rule_reads_live_subtypes_on_both_sides() {
    let opt = Card::from_name("Opt").unwrap();
    let provider = Card::from_name("Swiftfoot Boots").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &WARRIOR),
        (provider, &COWARD_RULE),
        (opt, &CHANGE_TO_COWARD),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let warrior = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let blocker = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let source = spawn(&mut game, p.other(), provider, Zone::Battlefield);
    let change = spawn(&mut game, p, opt, Zone::Hand);
    assert!(game.can_block_pair(blocker, warrior));
    cast(&mut game, change, Some(Target::Card(blocker)));
    settle(&mut game);
    assert!(game.has_subtype(blocker, "Coward"));
    assert!(!game.has_subtype(blocker, "Bear"));
    assert!(game.can_block_pair(blocker, bear));
    assert!(!game.can_block_pair(blocker, warrior));
    game.move_object(source, Zone::Graveyard);
    assert!(game.can_block_pair(blocker, warrior));
}

const UNATTACH: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::UnattachEquipmentTapBearer(Keywords::INDESTRUCTIBLE),
            players: PlayerSet::Controller,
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
            amount: 1,
            optional_skip: Some(0),
        }],
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn optional_untargeted_unattachment_picks_one_equipment_regardless_of_its_controller() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &UNATTACH)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let bearer = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let opponent = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let first = put(&mut game, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    let second = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    let other = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    for (equipment, recipient) in [(first, bearer), (second, bearer), (other, opponent)] {
        assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(recipient)));
    }
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    assert!(!declined.object_view(bearer).tapped);
    assert_eq!(
        declined.state.objects[first as usize].attached_to,
        Some(declined.object_ref(bearer))
    );

    let ineligible = Action::ChooseEffectObject {
        object: game.object_ref(other),
    };
    reject(&mut game, ineligible);
    let selected = Action::ChooseEffectObject {
        object: game.object_ref(first),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == selected)
        .unwrap();
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(p, game.revision(), index).unwrap();
    act(&mut game, selected.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, selected);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert!(game.state.objects[first as usize].attached_to.is_none());
    assert_eq!(
        game.state.objects[second as usize].attached_to,
        Some(game.object_ref(bearer))
    );
    assert!(game.object_view(bearer).tapped);
    assert!(game.keywords(bearer).contains(Keywords::INDESTRUCTIBLE));
    reach_combat_step(&mut game, Step::Upkeep);
    assert!(!game.keywords(bearer).contains(Keywords::INDESTRUCTIBLE));
}

const LOCK_UNTIL_NEXT_TURN: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PreventTargetAttackAndBlockUntilNextTurn,
            Instruction::PreventTargetActivationsUntilNextTurn,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_two_restrictions_follow_the_same_incarnation_until_the_resolving_players_next_turn() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &LOCK_UNTIL_NEXT_TURN)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let elf = spawn(&mut game, p.other(), Card::LlanowarElves, Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    let tap = Action::TapMana { card: elf };
    let mut unrestricted = game.clone();
    act(&mut unrestricted, Action::Pass);
    assert!(unrestricted.legal_actions().contains(&tap));

    cast(&mut game, spell, Some(Target::Card(elf)));
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert!(game.combat_restricted(elf, true));
    assert!(game.combat_restricted(elf, false));
    act(&mut game, Action::Pass);
    reject(&mut game, tap.clone());

    let mut returned = game.clone();
    returned.move_object(elf, Zone::Exile);
    returned.move_object(elf, Zone::Battlefield);
    assert!(!returned.combat_restricted(elf, true));
    assert!(!returned.combat_restricted(elf, false));

    reach_combat_step(&mut game, Step::Upkeep);
    assert_eq!(game.state.active, p.other());
    reject(&mut game, tap.clone());
    for _ in 0..96 {
        if game.state.active == p && game.state.step == Step::Upkeep {
            break;
        }
        pass_combat_choice(&mut game);
    }
    assert_eq!((game.state.active, game.state.step), (p, Step::Upkeep));
    assert!(!game.combat_restricted(elf, true));
    assert!(!game.combat_restricted(elf, false));
    act(&mut game, Action::Pass);
    assert!(game.legal_actions().contains(&tap));
}

const BLOCK_AND_FREEZE: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBlocksCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::PreventNextControllerUntap(Subject::Entering)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_blocker_freezes_only_the_exact_creature_it_was_declared_against() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLOCK_AND_FREEZE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let blocked = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let unblocked = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let blocker = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    reach_combat_step(&mut game, Step::Attackers);
    for card in [blocked, unblocked] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    reach_combat_step(&mut game, Step::Blockers);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: blocked,
        },
    );
    assert!(game.observe(p).next_controller_untap_locks.is_empty());
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);

    let mut returned = game.clone();
    returned.move_object(blocked, Zone::Exile);
    returned.move_object(blocked, Zone::Battlefield);
    settle(&mut returned);
    assert!(returned.observe(p).next_controller_untap_locks.is_empty());

    game.move_object(blocker, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(
        game.observe(p).next_controller_untap_locks,
        [game.object_ref(blocked)]
    );
    reach_combat_step(&mut game, Step::Upkeep);
    assert_eq!(game.state.active, p.other());
    assert_eq!(
        game.observe(p).next_controller_untap_locks,
        [game.object_ref(blocked)]
    );
    for _ in 0..96 {
        if game.state.active == p && game.state.step == Step::Upkeep {
            break;
        }
        pass_combat_choice(&mut game);
    }
    assert_eq!((game.state.active, game.state.step), (p, Step::Upkeep));
    assert!(game.object_view(blocked).tapped);
    assert!(!game.object_view(unblocked).tapped);
    assert!(game.observe(p).next_controller_untap_locks.is_empty());
}
