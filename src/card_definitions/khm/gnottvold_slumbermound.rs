pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    3,
                    &[ChoiceColor::Red, ChoiceColor::Green, ChoiceColor::Green],
                ))
            },
            one(TargetRule::LAND),
            &[
                Instruction::DESTROY,
                Instruction::create_tokens(Card::from_catalogue_id(9302), 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
