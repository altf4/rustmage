pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        one(TargetRule::CREATURE),
        &[Instruction::may(1), Instruction::TapOrUntap],
    )],
    ..CardRules::EMPTY
};
