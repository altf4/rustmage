pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 0,
            mana_component: true,
            sacrifice: false,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AllowAdditionalBlocks {
            subject: Subject::Source,
            additional: Some(1),
        }],
        sorcery: false,
        exhaust: false,
        once_per_turn: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
