// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::ManifestDread]),
        TriggeredAbility::untargeted(
            TriggerCondition::YouTurnPermanentFaceUp,
            &[Instruction::put_counters(
                Subject::Event,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
