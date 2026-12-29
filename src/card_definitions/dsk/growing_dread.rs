// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::ManifestDread]),
        TriggeredAbility::untargeted(
            TriggerCondition::YouTurnPermanentFaceUp,
            &[Instruction::PutCountersOnEventPermanent {
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
