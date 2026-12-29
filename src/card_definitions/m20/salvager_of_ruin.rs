const ACTIVATION: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(PERMANENT_KINDS),
            predicate: &TargetPredicate::EnteredGraveyardFromBattlefieldThisTurn,
        }),
        program: &[Instruction::RETURN_TO_HAND],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
