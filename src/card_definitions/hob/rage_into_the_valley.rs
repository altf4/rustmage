pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::NONE),
        &[
            Instruction::draw(1),
            Instruction::lose_life(1),
            Instruction::EnsureGoblinArmy,
            Instruction::AmassGoblins(2),
        ],
    ),
    ..CardRules::EMPTY
};
