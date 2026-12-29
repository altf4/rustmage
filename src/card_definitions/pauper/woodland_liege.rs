pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::subtypes(&["Beast"])),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
