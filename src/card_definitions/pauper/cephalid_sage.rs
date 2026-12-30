pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
        },
        &[Instruction::draw(3), Instruction::discard(2)],
    )],
    ..CardRules::EMPTY
};
