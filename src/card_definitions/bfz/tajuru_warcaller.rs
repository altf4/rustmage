pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
            "Ally",
        ]))),
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            2,
            2,
        )],
    )],
    ..CardRules::EMPTY
};
