pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::CreaturePowerAtLeast(3)),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
