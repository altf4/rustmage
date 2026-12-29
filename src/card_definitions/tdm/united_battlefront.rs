// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(2),
                filter: LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Kinds(PERMANENT_KINDS),
                    LibrarySelectionFilter::ExcludingKinds(CREATURE_KIND | LAND_KIND),
                ]),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(7),
            destination: LibraryPickDestination::Battlefield,
            public: false,
            maximum_mana_value: Some(AmountValue::Fixed(3)),
        })],
    ),
    ..CardRules::EMPTY
};
