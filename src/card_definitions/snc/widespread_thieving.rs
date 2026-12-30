// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(5),
            destination: LibraryPickDestination::Hideaway,
            public: false,
            maximum_mana_value: None,
        })]),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Multicolored,
                ordinal: None,
            },
            &[
                Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &ChoiceColor::ALL,
                    ))],
                    1,
                ),
                Instruction::PlayHideaway,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
