pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any),
            predicate: &TargetPredicate::EnteredGraveyardFromBattlefieldThisTurn,
        }),
        &[Instruction::return_targets(ReturnSpec::YOUR_CONTROL)],
    ),
    ..CardRules::EMPTY
};
