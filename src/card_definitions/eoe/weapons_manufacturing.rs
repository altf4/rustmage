// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::nontoken(ARTIFACT_KIND)),
        &[Instruction::create_tokens(Card(5538), 1)],
    )],
    ..CardRules::EMPTY
};
