use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const LOSS: &[TriggeredAbility] = &[TriggeredAbility {
    condition: TriggerCondition::Reflexive,
    targets: TargetPlan::NONE,
    program: &[Instruction::LoseGame(PlayerSet::Controller)],
}];

const GAMBIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExtraTurnWithoutDamagePrevention {
                end_trigger: Some(0),
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    triggers: LOSS,
    ..CardRules::EMPTY
};
const WITHOUT_LOSS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExtraTurnWithoutDamagePrevention { end_trigger: None },
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ABILITY)),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};

fn pass_from(game: &mut Game, step: Step) {
    game.state.step = step;
    game.give_priority();
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn inserted_turn_owns_the_prevention_rule_and_one_counterable_loss_trigger() {
    let creature = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &GAMBIT),
        (Card::from_name("Opt").unwrap(), &COUNTER),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let gambit = put(&mut game, p, "Divination", Zone::Hand);
        cast(&mut game, gambit, None);
        settle(&mut game);
        assert_eq!(game.object_view(gambit).zone, Zone::Exile);
        game.add_extra_turn(p.other(), false);
        pass_from(&mut game, Step::End);
        assert_eq!(game.state.active, p.other());
        assert!(!game.observe(p).damage_prevention_prohibited);
        pass_from(&mut game, Step::Main2);
        assert!(game.state.stack.is_empty());
        pass_from(&mut game, Step::End);
        assert_eq!(game.state.active, p);
        assert!(game.observe(p.other()).damage_prevention_prohibited);

        let subject = spawn(&mut game, p.other(), creature, Zone::Battlefield);
        game.add_counter(subject, CounterKind::Shield, 1);
        let burn = put(&mut game, p, "Shock", Zone::Hand);
        game.state.players[p.index()].mana = [8; 6];
        cast(&mut game, burn, Some(Target::Card(subject)));
        settle(&mut game);
        assert_eq!(game.object_view(subject).damage, 2);
        pass_from(&mut game, Step::Main2);
        let loss = game.state.stack.last().unwrap();
        assert_eq!(loss.source_identity().unwrap().0.card, gambit);
        assert_eq!(loss.controller, p);
        assert_eq!(loss.kind, StackKind::TriggeredAbility { ability: 0 });
        let mut countered = game.clone();
        let counter = put(&mut countered, p, "Opt", Zone::Hand);
        countered.state.players[p.index()].mana = [8; 6];
        let target = Target::Stack(loss.id);
        cast(&mut countered, counter, Some(target));
        settle(&mut countered);
        pass_from(&mut countered, Step::Main2);
        assert!(countered.state.stack.is_empty());
        assert_eq!(countered.outcome(), None);
        pass_from(&mut countered, Step::End);
        assert!(!countered.observe(p).damage_prevention_prohibited);

        settle(&mut game);
        assert_eq!(game.outcome(), Some(Outcome::Winner(p.other())));
    }
}

#[test]
fn skipping_the_scheduled_turn_discards_its_effects_and_a_cleaved_turn_has_no_loss() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &GAMBIT), (Card::Shock, &WITHOUT_LOSS)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let ordinary = put(&mut game, p, "Divination", Zone::Hand);
    let cleaved = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, cleaved, None);
    settle(&mut game);
    cast(&mut game, ordinary, None);
    settle(&mut game);
    game.state.turn_skips.get_or_insert_default()[p.index()] = 1;
    let saved = game.snapshot();
    pass_from(&mut game, Step::End);
    assert!(game.observe(p).damage_prevention_prohibited);
    pass_from(&mut game, Step::Main2);
    assert!(game.state.stack.is_empty());
    pass_from(&mut game, Step::End);
    assert_eq!(game.state.active, p.other());
    assert!(!game.observe(p).damage_prevention_prohibited);
    game.restore(&saved).unwrap();
    assert!(!game.observe(p).damage_prevention_prohibited);
    assert_eq!(game.observe(p).turn_schedule.unwrap().pending.len(), 2);
}

const CLASSIC_WEREWOLF_FRONT: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::NoSpellsCastLastTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::TransformSource],
    )],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};

const CLASSIC_WEREWOLF_BACK: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::AnyPlayerCastAtLeastTwoSpellsLastTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::TransformSource],
    )],
    ..CardRules::EMPTY
};

#[test]
fn classic_werewolf_upkeeps_use_committed_cast_counts_for_both_seats_of_the_last_actual_turn() {
    let front = Card::from_name("Ulvenwald Captive").unwrap();
    let back = Card::from_name("Ulvenwald Abomination").unwrap();
    let _fixture = fixture_rules::activate(&[
        (front, &CLASSIC_WEREWOLF_FRONT),
        (back, &CLASSIC_WEREWOLF_BACK),
    ]);
    let starting_cases = [
        (false, 0, false, true),
        (false, 1, false, false),
        (true, 1, false, false),
        (true, 2, false, true),
        (true, 2, true, true),
    ];
    for player in [Player::P0, Player::P1] {
        for (started_on_back, opposing_spells, skip_extra, should_transform) in starting_cases {
            let opponent = player.other();
            let mut game = scenario(player);
            let wolf = spawn(&mut game, player, front, Zone::Battlefield);
            if started_on_back {
                // This is also one actual spell by the active player. One more
                // cast by the other seat cannot meet a single player's threshold.
                let moon = put(&mut game, player, "Waxing Moon", Zone::Hand);
                cast(&mut game, moon, Some(Target::Card(wolf)));
                settle(&mut game);
                assert_eq!(game.object_view(wolf).name(), "Ulvenwald Abomination");
            }
            for _ in 0..opposing_spells {
                let shock = put(&mut game, opponent, "Shock", Zone::Hand);
                act(&mut game, Action::Pass);
                cast(&mut game, shock, Some(Target::Player(player)));
                settle(&mut game);
            }
            if skip_extra {
                game.add_extra_turn(player, false);
                game.state.turn_skips.get_or_insert_default()[player.index()] = 1;
            }
            let preturn = game.snapshot();
            pass_from(&mut game, Step::End);
            assert_eq!(game.state.active, opponent);
            assert_eq!(game.state.step, Step::Upkeep);
            assert_eq!(
                game.state.stack.len(),
                usize::from(should_transform),
                "back={started_on_back}, opposing casts={opposing_spells}, skipped extra={skip_extra}"
            );
            settle(&mut game);
            let expected_back = started_on_back ^ should_transform;
            let expected = if expected_back {
                "Ulvenwald Abomination"
            } else {
                "Ulvenwald Captive"
            };
            assert_eq!(game.object_view(wolf).name(), expected);
            let postturn = game.snapshot();
            game.restore(&preturn).unwrap();
            pass_from(&mut game, Step::End);
            settle(&mut game);
            assert_eq!(game.snapshot(), postturn);
        }
    }
}
