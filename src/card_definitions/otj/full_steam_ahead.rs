pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 2),
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::GrantAbilities(
                    Keywords::TRAMPLE.union(Keywords::MAX_ONE_BLOCKER),
                ),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
