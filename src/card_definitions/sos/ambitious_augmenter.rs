// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::INCREMENT,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfDiesWithCounters,
            &[Instruction::CreateTokensWithSourceCounters {
                token: Card::SosFractalToken,
                amount: 1,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
