const WIZARDS: &[BattlefieldFilter] = &[BattlefieldFilter {
    subtype: Some("Wizard"),
    ..BattlefieldFilter::YOURS
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::lose_life(2),
            Instruction::create_tokens(Card(5531), 1),
            Instruction::affect_group(
                WIZARDS,
                BattlefieldGroupEffect::Grow {
                    power: 1,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                },
            ),
            Instruction::affect_group(WIZARDS, BattlefieldGroupEffect::Grant(Keywords::LIFELINK)),
        ],
    ),
    ..CardRules::EMPTY
};
