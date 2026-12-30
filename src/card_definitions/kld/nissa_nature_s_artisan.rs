pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(3, TargetPlan::NONE, &[Instruction::gain_life(3)]),
        ActivatedAbility::loyalty(
            -4,
            TargetPlan::NONE,
            &[Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::All,
                    filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::HandWithBattlefieldEntries,
                },
                look: LibraryLook::Fixed(2),
                destination: LibraryPickDestination::Battlefield,
                public: true,
                maximum_mana_value: None,
            })],
        ),
        ActivatedAbility::loyalty(
            -12,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 5,
                    toughness: 5,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::TRAMPLE,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
