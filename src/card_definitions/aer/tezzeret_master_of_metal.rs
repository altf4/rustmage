// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(ARTIFACT_KIND),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilKinds(ARTIFACT_KIND),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            })],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::OPPONENT),
            &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND))),
            )],
        ),
        ActivatedAbility::loyalty(
            -8,
            one(TargetRule::OPPONENT),
            &[Instruction::GainControlOfTargetPlayersPermanents {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
