// Complete pinned Oracle and XMage behavior; gated pending validation.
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
            condition: TriggerCondition::LoyaltyAbilityActivatedRemoving(2),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
