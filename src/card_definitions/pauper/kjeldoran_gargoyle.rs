pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::FIRST_STRIKE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamage,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::DamageEventAmount,
        )],
    }],
    ..CardRules::EMPTY
};
