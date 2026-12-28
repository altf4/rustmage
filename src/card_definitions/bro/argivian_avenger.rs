pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow(Subject::Source, -1, -1),
            Instruction::ChooseGrantKeywords {
                subject: Subject::Source,
                choices: &[
                    Keywords::FLYING,
                    Keywords::VIGILANCE,
                    Keywords::DEATHTOUCH,
                    Keywords::HASTE,
                ],
            },
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
