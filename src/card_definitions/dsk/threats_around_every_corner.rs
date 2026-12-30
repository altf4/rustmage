// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::ManifestDread]),
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::FaceDown),
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::BasicLand,
                1,
                true,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
