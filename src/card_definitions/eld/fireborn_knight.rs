const ALTERNATIVES: &[ManaCost] = &[
    ManaCost {
        colored: [3, 0, 0, 1, 0, 0],
        generic: 0,
    },
    ManaCost {
        colored: [2, 0, 0, 2, 0, 0],
        generic: 0,
    },
    ManaCost {
        colored: [1, 0, 0, 3, 0, 0],
        generic: 0,
    },
    ManaCost {
        colored: [0, 0, 0, 4, 0, 0],
        generic: 0,
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DOUBLE_STRIKE,
    extras: &CardExtras {
        cost_alternatives: ALTERNATIVES,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [4, 0, 0, 0, 0, 0],
            alternatives: ALTERNATIVES,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            power: 1,
            toughness: 1,
        }],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
