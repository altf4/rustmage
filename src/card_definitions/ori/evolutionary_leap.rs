pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
            ..ActivationCost::mana(ManaCost::GREEN)
        },
        &[Instruction::SelectLibraryToHandRememberCount(
            LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilKinds(CREATURE_KIND),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            },
        )],
    )],
    ..CardRules::EMPTY
};
