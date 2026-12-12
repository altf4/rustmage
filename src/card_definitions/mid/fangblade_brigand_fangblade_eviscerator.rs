pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,
            tap: false,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Grow {
                subject: Subject::Source,
                power: 1,
                toughness: 0,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FIRST_STRIKE,
            },
        ],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
