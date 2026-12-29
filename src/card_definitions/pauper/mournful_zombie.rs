pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
        },
        one(TargetRule::PLAYER),
        &[Instruction::GainLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
