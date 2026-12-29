const CREATE_GOLEM: &[Instruction] = &[Instruction::create_tokens(Card(6682), 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: CREATE_GOLEM,
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::ArtifactEntriesThisTurn, 3),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            targets: TargetPlan::NONE,
            program: CREATE_GOLEM,
        },
    ],
    ..CardRules::EMPTY
};
