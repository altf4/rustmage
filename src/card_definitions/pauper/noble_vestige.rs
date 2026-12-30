pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Union(&[
            TargetRule::PLAYER,
            TargetRule::PLANESWALKER,
        ])),
        &[Instruction::PreventNextDamageToTarget {
            amount: AmountValue::Fixed(1),
        }],
    )],
    ..CardRules::EMPTY
};
