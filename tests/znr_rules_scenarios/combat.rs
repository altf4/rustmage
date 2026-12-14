use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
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
