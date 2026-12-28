const LOOT: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[
        Instruction::Draw(PlayerSet::Controller, 1),
        Instruction::Discard(PlayerSet::Controller, 1),
    ],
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
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
            ..LOOT
        },
    ],
    ..CardRules::EMPTY
};
