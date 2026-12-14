pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Boast,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModifyPlayerCreatures {
            players: PlayerSet::Controller,
            power: 1,
            toughness: 1,
            keywords: Keywords::NONE,
        }],
    }],
    ..CardRules::EMPTY
};
