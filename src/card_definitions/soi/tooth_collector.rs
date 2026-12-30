const SHRINK: &[Instruction] = &[Instruction::grow(Subject::Targets, -1, -1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: SHRINK,
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                event: &TriggerCondition::OPPONENT_UPKEEP,
            },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: SHRINK,
        },
    ],
    ..CardRules::EMPTY
};
