pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::Permanent {
            kinds: 0,
            subtypes: &["Ally"],
            tokens: None,
        })),
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::INDESTRUCTIBLE,
        )],
    )],
    ..CardRules::EMPTY
};
