pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(6),
            Instruction::may_discard(1, 1),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
