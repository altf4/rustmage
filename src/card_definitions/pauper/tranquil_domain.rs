pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::ENCHANTMENTS,
            predicates: &[TargetPredicate::WithoutSubtype("Aura")],
            effect: BattlefieldGroupEffect::Destroy,
        }],
    ),
    ..CardRules::EMPTY
};
