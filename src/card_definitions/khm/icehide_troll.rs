pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow(Subject::Source, 2, 0),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::Tap(Subject::Source),
        ],
        cycling: false,
        sorcery: false,
        exhaust: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        snow: true,
        activation_snow_costs: &[(0, 2)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
