pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[
                Instruction::may_sacrifice_remembering(
                    SacrificeFilter::CREATURE,
                    SacrificeValue::ManaValue,
                    1,
                ),
                Instruction::SearchSacrificedManaValue {
                    kinds: CREATURE_KIND,
                    increment: 1,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::mill(PlayerSet::Controller, 5),
                Instruction::SelectMilled(MilledSelectionSpec {
                    filter: MilledFilter::Kinds(CREATURE_KIND),
                    count: MilledCount::Range {
                        minimum: 0,
                        maximum: 5,
                    },
                    destination: MilledDestination::Hand,
                }),
            ],
        ),
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(7239), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
