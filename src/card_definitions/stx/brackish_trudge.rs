pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::LifeGainedThisTurn,
            minimum: 1,
        },
        exhaust: false,
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
    }],
    ..CardRules::EMPTY
};
