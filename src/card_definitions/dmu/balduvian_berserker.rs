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
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(AmountValue::SourceLastKnownPower)],
        },
    ],
    ..CardRules::EMPTY
};
