pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::damage(5),
            Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(5),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
            )),
        ],
    ),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Red]),
                    ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
                ],
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]))
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        )
    }],
    ..CardRules::EMPTY
};
