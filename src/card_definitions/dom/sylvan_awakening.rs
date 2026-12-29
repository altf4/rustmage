pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AnimatePermanentGroupUntilNextTurn {
            filters: &[BattlefieldFilter {
                kinds: 2,
                ..BattlefieldFilter::YOURS
            }],
            creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
            base: (2, 2),
            keywords: Keywords::REACH
                .union(Keywords::INDESTRUCTIBLE)
                .union(Keywords::HASTE),
        }],
    ),
    ..CardRules::EMPTY
};
