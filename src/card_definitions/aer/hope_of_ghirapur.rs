pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        one(TargetRule::Filtered {
            base: &TargetRule::PLAYER,
            predicate: &TargetPredicate::PlayerCombatDamagedBySource,
        }),
        &[Instruction::ProhibitNoncreatureCastingUntilNextTurn(
            PlayerSet::Targeted,
        )],
    )],
    ..CardRules::EMPTY
};
