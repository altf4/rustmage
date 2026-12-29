pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 0, 0, 1, 0],
                discard: true,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Hand,
            guard: ActivationGuard::Always,
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            targets: one(TargetRule::in_your_graveyard(0)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                colored: [0, 1, 0, 0, 0, 0],
                discard: true,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Hand,
            guard: ActivationGuard::Always,
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
    }],
    ..CardRules::EMPTY
};
