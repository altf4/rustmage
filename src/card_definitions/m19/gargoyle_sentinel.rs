pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RemoveKeywords {
                subject: Subject::Source,
                keywords: Keywords::DEFENDER,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            },
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
