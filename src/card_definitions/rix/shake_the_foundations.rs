pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::damage_group(
                BattlefieldGroup::CREATURES_WITHOUT_FLYING,
                AmountValue::Fixed(1),
            ),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
