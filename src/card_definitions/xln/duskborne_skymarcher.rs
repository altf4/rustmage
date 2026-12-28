const ATTACKING: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Creature,
    predicate: &TargetPredicate::Attacking,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            power: 1,
            toughness: 1,
        }],
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &ATTACKING,
            predicate: &TargetPredicate::Subtype("Vampire"),
        })),
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
