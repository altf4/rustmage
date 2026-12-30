pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::subtypes(&["Aura"])),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
