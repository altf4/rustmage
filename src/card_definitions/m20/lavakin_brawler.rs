pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Elemental"),
                ..CountFilter::controlled(0)
            })),
            power: 1,
            toughness: 0,
        }],
    }],
    ..CardRules::EMPTY
};
