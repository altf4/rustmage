const CREATURE_DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Creature,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
                colors: colors::GREEN,
                minimum: 5,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(CREATURE_DISCOUNT)],
        },
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                optional: false,
                reveal: true,
                remainder: LibraryRemainder::OptionalGraveyard,
            },
            look: LibraryLook::Fixed(1),
            destination: LibraryPickDestination::Hand,
            public: true,
            maximum_mana_value: None,
        })],
    )],
    ..CardRules::EMPTY
};
