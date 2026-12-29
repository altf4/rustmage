pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::scry(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::other_enters_you(EntryPredicate::ArtifactManaValueAtLeast(3)),
            &[Instruction::create_tokens(Card(5345), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
