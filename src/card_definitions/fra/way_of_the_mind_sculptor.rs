// Complete pinned Oracle and XMage behavior; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::EnsureJaceToken,
            Instruction::EmpowerJace(AmountValue::Fixed(5)),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::LoyaltyAbilityActivatedRemoving(2),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
