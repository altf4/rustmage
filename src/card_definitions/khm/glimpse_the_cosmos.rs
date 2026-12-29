pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(3),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::BottomAny,
            },
        ))],
    ),
    extras: &CardExtras {
        guarded_graveyard_alternative: Some(GuardedGraveyardAlternative {
            mana: ManaCost {
                generic: 0,
                colored: [0, 1, 0, 0, 0, 0],
            },
            condition: StatValue::Count(CountFilter {
                subtype: Some("Giant"),
                ..CountFilter::controlled(0)
            }),
            exile_on_graveyard: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
