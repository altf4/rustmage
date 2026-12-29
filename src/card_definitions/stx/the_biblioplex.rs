pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::HandSizeEither(0, 7),
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(generic(2))
                },
                &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                    LibraryLook::Fixed(1),
                    LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Kinds(INSTANT_OR_SORCERY),
                        optional: true,
                        reveal: true,
                        remainder: LibraryRemainder::OptionalGraveyard,
                    },
                ))],
            )
        },
    ],
    ..CardRules::EMPTY
};
