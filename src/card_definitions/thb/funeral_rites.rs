pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::lose_life(2),
            Instruction::mill(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
