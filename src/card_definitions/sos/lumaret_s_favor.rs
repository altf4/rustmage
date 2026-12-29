// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 2, 4)],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::LifeGainedThisTurn,
                minimum: 1,
                skip: 1,
            },
            Instruction::COPY_SPELL,
        ],
    )],
    ..CardRules::EMPTY
};
