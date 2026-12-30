pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                BattlefieldGroupEffect::Tap,
            ),
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::LIFELINK),
        ],
    ),
    ..CardRules::EMPTY
};
