pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter::CREATURE],
            predicates: &[TargetPredicate::Colors(2)],
            effect: BattlefieldGroupEffect::Tap,
        }],
    ),
    ..CardRules::EMPTY
};
