pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::enters(
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(5),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::AnyOf(&[
                        LibrarySelectionFilter::Subtype("Lesson"),
                        LibrarySelectionFilter::Subtype("Saga"),
                        LibrarySelectionFilter::Subtype("Shrine"),
                    ]),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::AnyOf(&[
                    CastFilter::Subtype("Lesson"),
                    CastFilter::Subtype("Saga"),
                    CastFilter::Subtype("Shrine"),
                ]),
                ordinal: None,
            },
            targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
    ],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
