pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::White])],
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Named(&["Human", "Warrior"]),
                    base: Some((3, 3)),
                    ..AnimationSpec::PERMANENT
                },
                colors: None,
                base_size: None,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Black]),
                    ManaCost::with_symbols(2, &[ChoiceColor::White; 2]),
                ],
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black; 2]))
            },
            &[Instruction::EvolveSource {
                required: "Warrior",
                types: &["Human", "Spirit", "Warrior"],
                stats: None,
                keywords: Keywords::TRAMPLE.union(Keywords::LIFELINK),
                ability: None,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[
                    ManaCost::with_symbols(
                        3,
                        &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Black],
                    ),
                    ManaCost::with_symbols(
                        3,
                        &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Black],
                    ),
                    ManaCost::with_symbols(3, &[ChoiceColor::White; 3]),
                ],
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black; 3]))
            },
            &[
                Instruction::IfSubjectSubtype {
                    subject: Subject::Source,
                    subtype: "Spirit",
                    skip: 1,
                },
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 5),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
