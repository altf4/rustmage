pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Mountain"),
            1,
        ))],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Hand,
        exhaust: false,
        cycling: true,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
