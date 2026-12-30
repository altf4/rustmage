pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(5),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Color(ChoiceColor::Blue),
                    LibrarySelectionFilter::Kinds(ARTIFACT_KIND),
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ),
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(5, &[ChoiceColor::Blue]))
            .with_self_sacrifice(),
        &[Instruction::ControlledCreaturesCannotBeBlockedThisTurn(
            PlayerSet::Controller,
        )],
    )],
    ..CardRules::EMPTY
};
