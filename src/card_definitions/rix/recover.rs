pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(1)),
        &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
