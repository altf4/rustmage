const CREATE_GOLEM: &[Instruction] = &[Instruction::create_tokens(Card(6682), 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::enters(CREATE_GOLEM),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::ArtifactEntriesThisTurn, 3),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            CREATE_GOLEM,
        ),
    ],
    ..CardRules::EMPTY
};
