pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnToHand,
                    filter: SacrificeFilter::SOURCE,
                }),
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            &[Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::Graveyard,
                },
                look: LibraryLook::Fixed(4),
                destination: LibraryPickDestination::BattlefieldTapped,
                public: true,
                maximum_mana_value: None,
            })],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]))
                },
                TargetPlan::up_to(
                    usize::MAX,
                    TargetRule::Filtered {
                        base: &TargetRule::in_your_graveyard(0),
                        predicate: &TargetPredicate::Nonlegendary,
                    },
                ),
                &[
                    Instruction::ActivationXWithMinimum {
                        symbols: 2,
                        minimum: 0,
                    },
                    Instruction::TargetsExactlyX,
                    Instruction::RETURN_TO_HAND,
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
