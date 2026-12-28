const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 1, 0, 0,
            ]))],
            ..ABILITY
        },
        ActivatedAbility {
            targets: one(TargetRule::Any),
            cost: ActivationCost {
                tap: true,
                colored: [0, 0, 0, 1, 0, 0],
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Damage(3)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
