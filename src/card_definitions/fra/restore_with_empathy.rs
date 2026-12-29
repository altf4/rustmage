pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        &[Instruction::RETURN_TO_HAND, Instruction::gain_life(4)],
    ),
    ..CardRules::EMPTY
};
