pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::Creature),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            power: 0,
            toughness: 1,
        }],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(
            0,
            SpellReduction {
                source_only: true,
                filter: CastFilter::Any,
                turn: CostTurn::Any,
                guard: StepGuard::Always,
                amount: SpellReductionAmount::Stat {
                    value: StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        kind: 16,
                        exclude: 0,
                        other: false,
                        relation: 0,
                        subtype: None,
                        basic: false,
                        cards_only: false,
                    }),
                    factor: 1,
                },
            },
        )],
    }],
    extras: &CardExtras {
        cost_reductions: &[SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            turn: CostTurn::Any,
            guard: StepGuard::Always,
            amount: SpellReductionAmount::Stat {
                value: StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    kind: 16,
                    exclude: 0,
                    other: false,
                    relation: 0,
                    subtype: None,
                    basic: false,
                    cards_only: false,
                }),
                factor: 1,
            },
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
