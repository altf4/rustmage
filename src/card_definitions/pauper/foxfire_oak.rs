pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 0, 3, 0, 0],
            mana_component: true,
            alternatives: &[
                ManaCost {
                    colored: [0, 0, 0, 2, 1, 0],
                    generic: 0,
                },
                ManaCost {
                    colored: [0, 0, 0, 1, 2, 0],
                    generic: 0,
                },
                ManaCost {
                    colored: [0, 0, 0, 0, 3, 0],
                    generic: 0,
                },
            ],
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            power: 3,
            toughness: 0,
        }],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
