// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::ManaValueBudget {
                    maximum_cards: 2,
                    maximum_total: 6,
                },
                filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(8),
            destination: LibraryPickDestination::Battlefield,
            public: false,
            maximum_mana_value: None,
        })],
    ),
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(3, &[ChoiceColor::Green])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
