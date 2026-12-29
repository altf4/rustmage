pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Black],
                    ))
                },
                &[Instruction::create_tokens(Card::from_catalogue_id(9294), 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
