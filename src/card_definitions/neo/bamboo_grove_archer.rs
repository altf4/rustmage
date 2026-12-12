pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEFENDER.union(Keywords::REACH),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
            colored: [0, 0, 0, 0, 1, 0],
            discard: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
