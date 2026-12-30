pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(3),
            Instruction::grow_group(BattlefieldGroup::OPPOSING_CREATURES, -3, 0),
        ],
    ),
    ..CardRules::EMPTY
};
