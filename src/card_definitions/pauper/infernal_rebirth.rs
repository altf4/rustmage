pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::in_your_graveyard(1),
            min: 1,
            max: 2,
        }),
        &[Instruction::RETURN_TO_HAND],
    ),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 0, 0],
            generic: 2,
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
        sorcery: false,
        cycling: true,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
