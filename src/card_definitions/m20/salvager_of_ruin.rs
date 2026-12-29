pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(PERMANENT_KINDS),
            predicate: &TargetPredicate::EnteredGraveyardFromBattlefieldThisTurn,
        }),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
