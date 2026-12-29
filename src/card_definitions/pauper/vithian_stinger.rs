pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Any),
            &[Instruction::damage(1)],
        ),
        ActivatedAbility::unearth(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
    ],
    ..CardRules::EMPTY
};
