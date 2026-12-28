pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::surveil(1)],
            sorcery: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Graveyard,
            cycling: false,
            cost: ActivationCost {
                generic: 2,
                colored: [2, 2, 0, 0, 2, 0],
                mana_component: true,
                exile_self: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 16,
                        relation: 0,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    constraint: TargetGroupConstraint::TotalManaValueAtMost(10),
                },
                min: 0,
                max: usize::MAX,
            }),
            program: &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
            sorcery: true,
            once_per_turn: false,
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledPermanentKeywords {
                kinds: 1,
                other: false,
                keywords: Keywords::VIGILANCE,
            },
            StaticAbilityFragment::ControlledCreatureActivation(0),
        ],
    }],
    ..CardRules::EMPTY
};
