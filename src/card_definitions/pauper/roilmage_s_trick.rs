pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: -1,
                    toughness: 0,
                    amount: AmountValue::ColorsSpent,
                    keywords: Keywords::NONE,
                },
            ),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
