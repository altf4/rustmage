pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::ZERO)
        },
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::ARTIFACT,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[Instruction::ActivationX, Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
