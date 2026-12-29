pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Kinds(ARTIFACT_KIND),
        }),
        &[Instruction::PreventNextDamageToTarget {
            amount: AmountValue::Fixed(2),
        }],
    )],
    ..CardRules::EMPTY
};
