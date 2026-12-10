pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::EnlistBonus,
            targets: TargetPlan::NONE,
            program: &[Instruction::ResolveEnlistBonus],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
            program: &[Instruction::DamageScaled(AmountValue::SourceLastKnownPower)],
        },
    ],
    ..CardRules::EMPTY
};
