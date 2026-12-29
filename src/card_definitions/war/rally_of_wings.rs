pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            ),
            Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    keyword: Keywords::FLYING,
                    ..CreatureFilter::YOURS
                }]),
                2,
                2,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
