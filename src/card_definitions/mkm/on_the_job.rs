pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 1),
            Instruction::create_tokens(Card(5296), 1),
        ],
    ),
    ..CardRules::EMPTY
};
