pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter::ENCHANTMENT],
            predicates: &[TargetPredicate::WithoutSubtype("Aura")],
            effect: BattlefieldGroupEffect::Destroy,
        }],
    ),
    ..CardRules::EMPTY
};
