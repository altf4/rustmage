// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CopyNextSpell { ability: 1 }]),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedSpellCastAny,
            &[Instruction::COPY_SPELL],
        ),
    ],
    ..CardRules::EMPTY
};
