pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(3)),
            &[Instruction::create_tokens(Card::from_catalogue_id(9303), 1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                6,
                &[ChoiceColor::Red, ChoiceColor::Green],
            )),
            &[
                Instruction::CastLibraryTopFree(4),
                Instruction::BottomLookedLibraryRandom,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
