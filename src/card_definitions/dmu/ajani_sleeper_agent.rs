pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::Compleated,
        )],
    }],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::RevealTopMoveIfElseMayBottom(
                LibrarySelectionFilter::Kinds(CREATURE_KIND | PLANESWALKER_KIND),
            )],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::up_to(3, TargetRule::CREATURE),
            &[
                Instruction::DistributeCounters {
                    total: AmountValue::Fixed(3),
                    kind: CounterKind::PlusOne,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::VIGILANCE,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(6981))],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        phyrexian_spell_symbols: &[PhyrexianSymbol::Hybrid {
            primary: ChoiceColor::Green,
            secondary: ChoiceColor::White,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
