pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 3,
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tokens(Card::from_catalogue_id(5286), 1),
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
        cycling: false,
        sorcery: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
