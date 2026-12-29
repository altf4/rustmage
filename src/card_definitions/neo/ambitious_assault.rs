pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 0),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledModifiedCreatures),
                minimum: 1,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
