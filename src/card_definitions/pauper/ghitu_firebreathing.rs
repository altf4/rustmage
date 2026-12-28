pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 1, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::NONE,
            program: &[Instruction::Grow {
                subject: Subject::Attached,
                power: 1,
                toughness: 0,
            }],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 1, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    keywords: Keywords::FLASH,

    ..CardRules::EMPTY
};
