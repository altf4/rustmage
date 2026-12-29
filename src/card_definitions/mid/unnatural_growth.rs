pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_BEGINNING_OF_COMBAT,
        &[Instruction::DoublePlayerCreatureStats(
            PlayerSet::Controller,
        )],
    )],
    ..CardRules::EMPTY
};
