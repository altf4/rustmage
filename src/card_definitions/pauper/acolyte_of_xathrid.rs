pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        one(TargetRule::PLAYER),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
