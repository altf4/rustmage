pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::GainControlTargetsUntilSourceLeaves],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::RequireOpposingAttacksUntilNextTurn],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::PermanentsDealPowerDamageToThemselves(&[
                BattlefieldFilter {
                    tapped: Some(true),
                    ..BattlefieldFilter::CREATURE
                },
            ])],
        },
    ],
    ..CardRules::EMPTY
};
