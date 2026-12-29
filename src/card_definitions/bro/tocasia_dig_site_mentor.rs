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
            targets: TargetPlan::up_to(
                usize::MAX,
                TargetRule::Grouped {
                    base: &TargetRule::in_your_graveyard(16),
                    constraint: TargetGroupConstraint::TotalManaValueAtMost(10),
                },
            ),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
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
