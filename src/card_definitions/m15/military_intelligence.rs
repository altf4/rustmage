pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::YourTurn,
            event: &TriggerCondition::PlayerAttacksWithAtLeast(2),
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
