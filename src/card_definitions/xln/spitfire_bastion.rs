pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
            one(TargetRule::Any),
            &[Instruction::damage(3)],
        ),
    ],
    ..CardRules::EMPTY
};
