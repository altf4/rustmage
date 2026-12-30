pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
            event: &TriggerCondition::SelfAttacks,
        },
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
