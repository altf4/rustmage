pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::YourTurn,
            event: &TriggerCondition::LifeLost {
                relation: CastRelation::Opponent,
            },
        },
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::LifeEventAmount,
        )],
    )],
    ..CardRules::EMPTY
};
