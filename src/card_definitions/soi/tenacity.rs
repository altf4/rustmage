pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::ModifyThenUntap {
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
                keywords: Keywords::LIFELINK,
            },
        )],
    ),
    ..CardRules::EMPTY
};
