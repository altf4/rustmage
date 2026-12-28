pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::from_catalogue_id(8983), 2)],
    ),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            colored: [0, 0, 0, 2, 0, 0],
            mana_component: true,
            discard: true,
            alternatives: &[
                ManaCost {
                    generic: 0,
                    colored: [0, 1, 0, 1, 0, 0],
                },
                ManaCost {
                    generic: 0,
                    colored: [0, 2, 0, 0, 0, 0],
                },
            ],
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    }],
    ..CardRules::EMPTY
};
