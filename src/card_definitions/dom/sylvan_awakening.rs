pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AnimatePermanentGroupUntilNextTurn {
            filters: &[BattlefieldFilter {
                kinds: 2,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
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
