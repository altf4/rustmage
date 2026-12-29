const TAP: ActivationCost = ActivationCost {
    tap: true,
    ..ActivationCost::ZERO
};
const CONTROLLED_BASIC: TargetRule = TargetRule::Filtered {
    base: &TargetRule::your_permanent(LAND_KIND),
    predicate: &TargetPredicate::Basic,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::VIGILANCE,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: TAP,
            targets: TargetPlan::NONE,
            program: &[Instruction::DeployFilteredHandPermanents {
                maximum: 1,
                filter: SearchFilter::BasicLand,
            }],
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: TAP,
            targets: one(CONTROLLED_BASIC),
            program: &[Instruction::RETURN_TO_HAND],
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
