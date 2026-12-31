pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::SacrificeSource],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(3)],
        },
    ],
    ..CardRules::EMPTY
};
