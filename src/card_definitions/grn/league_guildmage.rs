pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 1, 0, 0, 0, 0],
                generic: 3,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 1, 0, 0],
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::ManaValueExactly {
                base: &TargetRule::YourSpellKinds { kinds: 4 | 8 },
                amount: AmountValue::ChosenX,
                value: None,
            }),
            program: &[
                Instruction::ActivationX,
                Instruction::CopyTargetSpell {
                    group: 0,
                    retarget: true,
                    exceptions: CopyExceptions::NONE,
                },
            ],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
