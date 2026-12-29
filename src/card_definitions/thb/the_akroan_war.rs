pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::GainControlTargetsUntilSourceLeaves],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::RequireOpposingAttacksUntilNextTurn],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::PermanentsDealPowerDamageToThemselves(&[
                BattlefieldFilter {
                    tapped: Some(true),
                    ..BattlefieldFilter::CREATURE
                },
            ])],
        ),
    ],
    ..CardRules::EMPTY
};
