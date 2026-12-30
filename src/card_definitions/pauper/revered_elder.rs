pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(1)),
        &[Instruction::PreventNextDamageToSource(AmountValue::Fixed(
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
