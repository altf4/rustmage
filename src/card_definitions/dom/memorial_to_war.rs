pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(4, &[ChoiceColor::Red]))
                .with_self_sacrifice(),
            one(TargetRule::LAND),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};
