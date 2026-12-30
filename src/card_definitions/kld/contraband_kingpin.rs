pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::kinds(ARTIFACT_KIND)),
        &[Instruction::scry(1)],
    )],
    ..CardRules::EMPTY
};
