pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::ENCHANTMENTS,
                BattlefieldGroupEffect::Destroy,
            ),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
