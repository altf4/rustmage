pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::damage_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    without: Keywords::FLYING,
                    ..BattlefieldFilter::CREATURE
                }]),
                AmountValue::Fixed(1),
            ),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
