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
    targets: one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1,
        relation: 0,
        other: true,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }),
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
