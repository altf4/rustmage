pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 1,
                colored: [0, 0, 1, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Grow {
                subject: Subject::Source,
                power: 1,
                toughness: 1,
            }],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                colored: [0, 0, 0, 0, 1, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseColor,
                Instruction::SetColors {
                    subject: Subject::Source,
                    colors: ColorValue::Chosen,
                    duration: AnimationDuration::EndOfTurn,
                },
            ],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
