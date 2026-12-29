const VAMPIRE: Card = Card::from_catalogue_id(5575);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::White])),
            &[Instruction::create_tokens(VAMPIRE, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
