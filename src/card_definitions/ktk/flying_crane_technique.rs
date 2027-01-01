pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Untap {
                power: 0,
                toughness: 0,
                keywords: Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
            },
        )],
    ),
    ..CardRules::EMPTY
};
