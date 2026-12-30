const COUNTER: &[Instruction] = &[Instruction::put_counters(
    Subject::Targets,
    CounterKind::PlusOne,
    1,
)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::CREATURE),
            program: COUNTER,
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                event: &TriggerCondition::OPPONENT_UPKEEP,
            },
            targets: one(TargetRule::CREATURE),
            program: COUNTER,
        },
    ],
    ..CardRules::EMPTY
};
