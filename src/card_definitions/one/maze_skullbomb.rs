const DRAW: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        sacrifice: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        DRAW,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 0, 0, 1, 0],
                ..DRAW.cost
            },
            targets: one(TargetRule::creature_you_control()),
            program: &[
                Instruction::Grow {
                    subject: Subject::Targets,
                    power: 3,
                    toughness: 3,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
            sorcery: true,
            ..DRAW
        },
    ],
    ..CardRules::EMPTY
};
