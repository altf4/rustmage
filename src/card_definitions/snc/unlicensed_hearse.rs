const EXILED: StatExpr = StatExpr {
    value: StatValue::LinkedExileCardCount,
    multiplier: 1,
    offset: 0,
};
const SIZE: DynamicStats = DynamicStats {
    power: Some(EXILED),
    toughness: Some(EXILED),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 0,
                        relation: -1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    constraint: TargetGroupConstraint::SameGraveyard,
                },
                min: 0,
                max: 2,
            }),
            program: &[Instruction::ExileGraveTargetsLinked],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost::ZERO,
            targets: TargetPlan::NONE,
            program: &[Instruction::Crew { minimum: 2 }],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, SIZE)],
    }],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 0,
            toughness: 0,
        }),
        dynamic_stats: Some(SIZE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
