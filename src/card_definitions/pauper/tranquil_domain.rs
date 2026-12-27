pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter {
                kinds: 32,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            predicate: &TargetPredicate::WithoutSubtype("Aura"),
            effect: BattlefieldGroupEffect::Destroy,
        }],
    ),
    ..CardRules::EMPTY
};
