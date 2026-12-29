pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::Colors(2)],
            effect: BattlefieldGroupEffect::Tap,
        }],
    ),
    ..CardRules::EMPTY
};
