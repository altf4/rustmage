// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::EnsureJaceToken,
            Instruction::EmpowerJace(AmountValue::Fixed(5)),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::LoyaltyAbilityActivated,
            &[
                Instruction::gain_life(1),
                Instruction::AdditionalLandPlays(AmountValue::Fixed(1)),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
