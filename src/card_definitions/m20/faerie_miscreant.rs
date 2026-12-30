pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(StatValue::OtherNamedCreatures("Faerie Miscreant"), 1),
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
