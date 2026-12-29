pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(0)), &[Instruction::RETURN_TO_HAND]),
    ..CardRules::EMPTY
};
