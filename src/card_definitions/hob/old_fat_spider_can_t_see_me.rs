// Whole Oracle body; pinned XMage inventory confirms no implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::GrantTargetHexproofUntilSourceLeaves],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::PreventTargetDamageUntilSourceLeaves],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
