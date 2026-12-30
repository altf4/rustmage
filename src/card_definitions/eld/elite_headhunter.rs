pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Black,
                    ChoiceColor::Red,
                    ChoiceColor::Red,
                    ChoiceColor::Red,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                    ChoiceColor::Red,
                    ChoiceColor::Red,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                    ChoiceColor::Black,
                    ChoiceColor::Red,
                ],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 4]),
        ],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            alternatives: &[
                ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Black, ChoiceColor::Red, ChoiceColor::Red],
                ),
                ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Black, ChoiceColor::Black, ChoiceColor::Red],
                ),
                ManaCost::with_symbols(0, &[ChoiceColor::Black; 3]),
            ],
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[
                        CostMatch::OtherKinds(CREATURE_KIND),
                        CostMatch::Kinds(ARTIFACT_KIND),
                    ],
                },
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red; 3]))
        },
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::damage(2)],
    )],
    ..CardRules::EMPTY
};
