// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::EnsureJaceToken,
                Instruction::EmpowerJace(AmountValue::Fixed(5)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::LoyaltyAbilityActivated,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::gain_life(1),
                Instruction::AdditionalLandPlays(AmountValue::Fixed(1)),
            ],
        },
    ],
    ..CardRules::EMPTY
};
