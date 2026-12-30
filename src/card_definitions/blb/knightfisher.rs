pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::nontoken_subtypes(&["Bird"])),
        &[Instruction::create_tokens(Card(5317), 1)],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
