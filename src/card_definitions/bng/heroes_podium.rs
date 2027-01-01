pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        // Every recipient is itself one of the creatures counted, even if
        // the Podium has become a creature.
        fragments: &[
            StaticAbilityFragment::ControlledLegendaryCreatureScaling {
                value: StatValue::LegendaryCreaturesYouControl,
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
            StaticAbilityFragment::ControlledLegendaryCreatureBonus(Stats {
                power: -1,
                toughness: -1,
            }),
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::ZERO),
        &[
            Instruction::ActivationX,
            Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::ChosenX,
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::AllOf(&[
                        LibrarySelectionFilter::Kinds(CREATURE_KIND),
                        LibrarySelectionFilter::Legendary,
                    ]),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            )),
        ],
    )],
    ..CardRules::EMPTY
};
