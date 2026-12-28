pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamage,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::DamageEventAmount,
        )],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 1,
            colored: [0, 0, 1, 0, 0, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
