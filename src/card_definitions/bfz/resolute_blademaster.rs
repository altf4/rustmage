pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
            "Ally",
        ]))),
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::DOUBLE_STRIKE,
        )],
    )],
    ..CardRules::EMPTY
};
