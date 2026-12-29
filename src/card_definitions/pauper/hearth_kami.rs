pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::ZERO).with_self_sacrifice(),
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::ARTIFACT,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[Instruction::ActivationX, Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
