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
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Giant"),
                basic: false,
                other: false,
                cards_only: false,
            }),
            exile_on_graveyard: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
