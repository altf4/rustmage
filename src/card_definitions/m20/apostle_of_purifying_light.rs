pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::PROTECTION_BLACK,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::Exile],
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
