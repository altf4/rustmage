pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Cleric"),
                ..CountFilter::battlefield(CastRelation::Any, 0)
            })),
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};
