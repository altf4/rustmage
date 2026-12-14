pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        program: &[Instruction::Damage(1)],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
