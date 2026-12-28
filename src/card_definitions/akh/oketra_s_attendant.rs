pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            guard: ActivationGuard::Always,
            cycling: true,
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                discard: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 3,
                colored: [2, 0, 0, 0, 0, 0],
                mana_component: true,
                exile_self: true,
                ..ActivationCost::ZERO
            },
            ..rustmage_card_types::engine::embalm::TEMPLATE
        },
    ],
    ..CardRules::EMPTY
};
