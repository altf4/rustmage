pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::Matching(&[BattlefieldFilter::ENCHANTMENT]),
            predicates: &[TargetPredicate::WithoutSubtype("Aura")],
            effect: BattlefieldGroupEffect::Destroy,
        }],
    ),
    ..CardRules::EMPTY
};
