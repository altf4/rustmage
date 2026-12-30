pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
