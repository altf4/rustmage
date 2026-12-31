pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::Permanent {
            kinds: 0,
            subtypes: &["Ally"],
            tokens: None,
        })),
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::FIRST_STRIKE,
        )],
    )],
    ..CardRules::EMPTY
};
