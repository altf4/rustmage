pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            2,
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(PERMANENT_KINDS),
                predicate: &TargetPredicate::EnteredGraveyardFromBattlefieldThisTurn,
            },
        ),
        &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
    ),
    ..CardRules::EMPTY
};
