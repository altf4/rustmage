pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::exile_and_play_through_next_turn(4)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::SpellCast,
                ability: 3,
                once: false,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::SpellCast,
                ability: 3,
                once: false,
            }],
        ),
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
