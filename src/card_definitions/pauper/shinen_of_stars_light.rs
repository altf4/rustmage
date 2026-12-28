pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            discard: true,
            generic: 1,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Hand,
        targets: one(TargetRule::Creature),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FIRST_STRIKE,
        }],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    keywords: Keywords::FIRST_STRIKE,
    ..CardRules::EMPTY
};
