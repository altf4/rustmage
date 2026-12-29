// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Amount(AmountValue::Stat(StatValue::Count(
                    CountFilter::controlled(ARTIFACT_KIND),
                ))),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
