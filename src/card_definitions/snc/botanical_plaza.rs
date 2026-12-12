pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: 17,
                amount: 1,
            })],
            exhaust: false,
            guard: ActivationGuard::Always,
            targets: TargetPlan::NONE,
            sorcery: false,
            once_per_turn: false,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 1, 0],
                generic: 2,
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            exhaust: false,
            guard: ActivationGuard::Always,
            targets: TargetPlan::NONE,
            sorcery: false,
            once_per_turn: false,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
        },
    ],
    ..CardRules::EMPTY
};
