pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[Instruction::ChooseTargetColorsUntilEndTurn],
        ),
    ],
    ..CardRules::EMPTY
};
