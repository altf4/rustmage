pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::CREATURE),
        &[Instruction::PreventNextDamageToTarget {
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Cleric"),
                ..CountFilter::battlefield(CastRelation::Any, 0)
            })),
        }],
    )],
    ..CardRules::EMPTY
};
