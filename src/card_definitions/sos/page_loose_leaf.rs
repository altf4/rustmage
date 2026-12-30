// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::DiscardNamed("Page, Loose Leaf"),
                    filter: SacrificeFilter {
                        other: true,
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(INSTANT_OR_SORCERY),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilKinds(INSTANT_OR_SORCERY),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            })],
        ),
    ],
    ..CardRules::EMPTY
};
