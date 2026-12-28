pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: true,
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Island"),
            1,
        ))],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
