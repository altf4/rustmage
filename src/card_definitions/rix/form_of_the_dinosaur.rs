pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SetControllerLife(ResolvedStatValue::Fixed(15))],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::DamageTargetAndTakeItsPowerDamage(15)],
        },
    ],
    ..CardRules::EMPTY
};
