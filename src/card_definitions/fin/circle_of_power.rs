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
            Instruction::grow_group(BattlefieldGroup::Matching(WIZARDS), 1, 0),
            Instruction::grant_group(BattlefieldGroup::Matching(WIZARDS), Keywords::LIFELINK),
        ],
    ),
    ..CardRules::EMPTY
};
