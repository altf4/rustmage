const LOYALTY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    guard: ActivationGuard::Always,
    exhaust: false,
    cycling: false,
    sorcery: true,
    once_per_turn: false,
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
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::RevealTopMoveIfElseMayBottom(
                LibrarySelectionFilter::Kinds(CREATURE_KIND | PLANESWALKER_KIND),
            )],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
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
            cost: ActivationCost {
                loyalty: Some(-6),
                ..ActivationCost::ZERO
            },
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
