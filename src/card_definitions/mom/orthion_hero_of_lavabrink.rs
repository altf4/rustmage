const COPY: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        colored: [0, 0, 0, 1, 0, 0],
        generic: 1,
        tap: true,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
    program: &[
        Instruction::CreateTargetCopiesWithPermanentKeywordsAndDelayedSacrifice {
            amount: 1,
            keywords: Keywords::HASTE,
        },
    ],
    sorcery: true,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        COPY,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 3, 0, 0],
                generic: 6,
                ..COPY.cost
            },
            program: &[
                Instruction::CreateTargetCopiesWithPermanentKeywordsAndDelayedSacrifice {
                    amount: 5,
                    keywords: Keywords::HASTE,
                },
            ],
            ..COPY
        },
    ],
    ..CardRules::EMPTY
};
