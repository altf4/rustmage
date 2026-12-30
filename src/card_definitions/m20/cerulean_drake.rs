pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::PROTECTION_RED),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::SpellTargetsPlayer(CastRelation::You)),
        &[Instruction::Counter],
    )],
    ..CardRules::EMPTY
};
