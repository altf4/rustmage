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
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::Damage(3)]),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::DeclaredAttackersThisTurn,
            minimum: 1,
        },
        cost: ActivationCost {
            colored: [0, 0, 0, 2, 0, 0],
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
