pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        one(TargetRule::CREATURE),
        &[Instruction::may(1), Instruction::TapOrUntap],
    )],
    ..CardRules::EMPTY
};
