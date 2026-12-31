pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(4, &[ChoiceColor::Red]))
                .with_self_sacrifice(),
            one(TargetRule::Any),
            &[Instruction::damage(2)],
        ),
    ],
    ..CardRules::EMPTY
};
