pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PermanentEntryCausedAbilityToTrigger,
        &[Instruction::counter_unless_pay(
            CounterSubject::RelatedAbilityController,
            2,
        )],
    )],
    ..CardRules::EMPTY
};
