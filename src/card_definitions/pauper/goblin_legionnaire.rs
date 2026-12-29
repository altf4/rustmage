pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::RED).with_self_sacrifice(),
            one(TargetRule::Any),
            &[Instruction::damage(2)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::WHITE).with_self_sacrifice(),
            one(TargetRule::Any),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(2),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
