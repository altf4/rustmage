pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::ControlledNonSkeletonCreatureDiedThisTurn,
        origin: ActivationOrigin::Graveyard,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToBattlefield { tapped: true }],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};
