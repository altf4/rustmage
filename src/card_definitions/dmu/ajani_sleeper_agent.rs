const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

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
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[Instruction::RevealTopMoveIfElseMayBottom(
                LibrarySelectionFilter::Kinds(CREATURE_KIND | PLANESWALKER_KIND),
            )],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: TargetPlan::up_to(3, TargetRule::CREATURE),
            program: &[
                Instruction::DistributeCounters {
                    total: AmountValue::Fixed(3),
                    kind: CounterKind::PlusOne,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::VIGILANCE,
                },
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-6),
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(6981))],
            ..LOYALTY
        },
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
