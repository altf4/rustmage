pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 1),
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::Colors(1 << ChoiceColor::White.index())],
                effect: BattlefieldGroupEffect::Grant(Keywords::FIRST_STRIKE),
            },
        ],
    ),
    ..CardRules::EMPTY
};
