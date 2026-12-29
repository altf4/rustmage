pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                3,
                &[ChoiceColor::Red, ChoiceColor::Green, ChoiceColor::Green],
            ))
            .with_self_sacrifice(),
            one(TargetRule::LAND),
            &[
                Instruction::DESTROY,
                Instruction::create_tokens(Card::from_catalogue_id(9302), 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
