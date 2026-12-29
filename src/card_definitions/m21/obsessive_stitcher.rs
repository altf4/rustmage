const LOOT: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::draw(1), Instruction::discard(1)],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[
        LOOT,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 1, 1, 0, 0, 0],
                generic: 2,
                mana_component: true,
                sacrifice: true,
                ..LOOT.cost
            },
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
            ..LOOT
        },
    ],
    ..CardRules::EMPTY
};
