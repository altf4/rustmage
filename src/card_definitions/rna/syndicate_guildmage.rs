const TAP: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    exhaust: false,
    cycling: false,
    once_per_turn: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 1,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::PowerAtLeast(4),
            }),
            program: &[Instruction::Tap],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 1, 0, 0, 0],
                generic: 4,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: true,
                },
                TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 64,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
            ])),
            program: &[Instruction::Damage(2)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
