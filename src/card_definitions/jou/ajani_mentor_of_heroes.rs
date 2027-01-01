pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::between(1, 3, TargetRule::YOUR_CREATURE),
            &[Instruction::DistributeCounters {
                total: AmountValue::Fixed(3),
                kind: CounterKind::PlusOne,
            }],
        ),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(4),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::AnyOf(&[
                        LibrarySelectionFilter::Subtype("Aura"),
                        LibrarySelectionFilter::Kinds(CREATURE_KIND | PLANESWALKER_KIND),
                    ]),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomAny,
                },
            ))],
        ),
        ActivatedAbility::loyalty(-8, TargetPlan::NONE, &[Instruction::gain_life(100)]),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
