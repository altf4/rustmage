// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::All,
                    filter: LibrarySelectionFilter::NonlandPermanent,
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomAny,
                },
                look: LibraryLook::Fixed(3),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            })],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::CREATURE),
            &[Instruction::ExileAndGainLifeEqualPower],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::PutControlledPermanentCounterBatch {
                all: &[(
                    ControlledPermanentFilter {
                        all_kinds: CREATURE_KIND,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::PlusOne,
                    5,
                )],
                other: &[(
                    ControlledPermanentFilter {
                        all_kinds: PLANESWALKER_KIND,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::Loyalty,
                    5,
                )],
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
