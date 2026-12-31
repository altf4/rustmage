pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(4, &[ChoiceColor::Black]))
                .with_self_sacrifice(),
            one(TargetRule::OPPONENT),
            &[Instruction::sacrifice(
                PlayerSet::Targeted,
                SacrificeFilter::CREATURE,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
