pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::NontokenCreatureEntersYouWithoutSameName,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
