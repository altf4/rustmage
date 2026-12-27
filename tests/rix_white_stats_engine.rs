//! Exact live-stat and previous-turn checks used by Rivals white rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const HOPE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::PowerAtLeastStat(StatValue::ControllerLife),
        })),
        &[Instruction::Exile],
    ),
    ..CardRules::EMPTY
};

const UPKEEP_LOSS: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::Any,
            guard: StepGuard::LostLifeLastTurn,
        },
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
fn target_power_uses_casters_life_at_selection_and_on_resolution() {
    let player = Player::P0;
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &HOPE)]);
    let mut game = scenario(player);
    game.state.players[player.index()].life = 4;
    let exile = spawn(&mut game, player, spell, Zone::Hand);
    let gain = put(&mut game, player, "Revitalize", Zone::Hand);
    let equal = put(
        &mut game,
        player.other(),
        "Baloth Gorger",
        Zone::Battlefield,
    );
    let weaker = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );

    act(&mut game, Action::AnnounceCast { card: exile });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(weaker),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(equal),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    let mut before_gain = game.clone();
    settle(&mut before_gain);
    assert_eq!(before_gain.object_view(equal).zone, Zone::Exile);

    cast(&mut game, gain, None);
    settle(&mut game);
    assert_eq!(game.observe(player).players[player.index()].life, 7);
    assert_eq!(game.object_view(equal).zone, Zone::Battlefield);
    assert_eq!(game.object_view(exile).zone, Zone::Graveyard);
}

#[test]
fn upkeep_checks_last_turns_gross_life_loss_for_the_source_controller() {
    let player = Player::P0;
    let witness = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(witness, &UPKEEP_LOSS)]);
    let mut game = scenario(player);
    let first_turn = game.state.turn;
    let ours = spawn(&mut game, player, witness, Zone::Battlefield);
    let theirs = spawn(&mut game, player.other(), witness, Zone::Battlefield);
    let loss = put(&mut game, player, "Shock", Zone::Hand);
    let gain = put(&mut game, player, "Revitalize", Zone::Hand);
    let beginning_life = game.observe(player).players[player.index()].life;

    cast(&mut game, loss, Some(Target::Player(player)));
    settle(&mut game);
    cast(&mut game, gain, None);
    settle(&mut game);
    assert_eq!(
        game.observe(player).players[player.index()].life,
        beginning_life + 1
    );

    for turn in [first_turn + 1, first_turn + 2] {
        for _ in 0..128 {
            if game.state.turn == turn && game.state.step == Step::Main1 {
                break;
            }
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::Pass
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                        | Action::PutTrigger { .. }
                )
            });
        }
        assert_eq!(game.state.turn, turn);
        assert_eq!(game.state.step, Step::Main1);
        assert_eq!(game.counter_count(ours, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(theirs, CounterKind::PlusOne), 0);
        assert_eq!(
            game.observe(player).players[player.index()].lost_life_last_turn,
            turn == first_turn + 1
        );
    }
}
