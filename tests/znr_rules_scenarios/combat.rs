use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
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
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseGame(PlayerSet::PlayersAttackedBySource)],
    }],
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
        if game.state.step == step {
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
    for attacking_a_player in [false, true] {
        let mut game = scenario(Player::P0);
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
            attacking_a_player.then_some(Outcome::Winner(Player::P0))
        );
    }
}
