pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::IfTargetHasToxic { skip: 1 },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
