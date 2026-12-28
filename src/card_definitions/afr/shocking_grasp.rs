pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::grow(Subject::Targets, -2, 0),
            Instruction::draw(1),
        ],
    ),

    ..CardRules::EMPTY
};
