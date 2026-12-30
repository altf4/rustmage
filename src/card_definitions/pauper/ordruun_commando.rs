pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::WHITE),
        &[Instruction::PreventNextDamageToSource(AmountValue::Fixed(
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
