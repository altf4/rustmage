pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            predicate: &TargetPredicate::WithoutColors(1),
            effect: BattlefieldGroupEffect::Grow {
                power: -1,
                toughness: -1,
            },
        }],
    ),
    ..CardRules::EMPTY
};
