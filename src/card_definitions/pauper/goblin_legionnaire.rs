pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
            },
            one(TargetRule::Any),
            &[Instruction::damage(2)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
            },
            one(TargetRule::Any),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(2),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
