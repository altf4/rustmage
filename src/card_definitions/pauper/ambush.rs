pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::Blocking],
            effect: BattlefieldGroupEffect::Grant(Keywords::FIRST_STRIKE),
        }],
    ),
    ..CardRules::EMPTY
};
