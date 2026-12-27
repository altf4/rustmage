pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(0)), &[Instruction::Untap]),
    ..CardRules::EMPTY
};
