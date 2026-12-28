pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::IfTargetHasToxic { skip: 1 },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
