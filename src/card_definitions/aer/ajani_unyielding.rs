// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(2),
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
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-2),
                one(TargetRule::CREATURE),
                &[Instruction::ExileAndGainLifeEqualPower],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-9),
                &[Instruction::PutControlledPermanentCounterBatchWithOthers {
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
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
