pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::AttackingOrBlocking,
            }),
            &[Instruction::damage(1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Any),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(1),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
