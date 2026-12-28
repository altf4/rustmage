const GRANT: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        life: 2,
        ..ActivationCost::ZERO
    },
    program: &[],
    targets: TargetPlan::NONE,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    sorcery: false,
    exhaust: false,
    cycling: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[
        ActivatedAbility {
            program: &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            }],
            ..GRANT
        },
        ActivatedAbility {
            program: &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::VIGILANCE,
            }],
            ..GRANT
        },
    ],
    ..CardRules::EMPTY
};
