pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::ChooseGrantKeywords {
            subject: Subject::Targets,
            choices: &[
                Keywords::PROTECTION_WHITE,
                Keywords::PROTECTION_BLUE,
                Keywords::PROTECTION_BLACK,
                Keywords::PROTECTION_RED,
                Keywords::PROTECTION_GREEN,
            ],
        }],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
