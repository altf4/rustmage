const ACTIVATE: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::PROTECTION_PLANESWALKERS,
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(object(PLANESWALKER_KIND)),
            program: &[Instruction::damage(1)],
            ..ACTIVATE
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 3,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
            ..ACTIVATE
        },
    ],
    ..CardRules::EMPTY
};
