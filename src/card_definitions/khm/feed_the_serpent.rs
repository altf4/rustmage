pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(65)), &[Instruction::Exile]),
    ..CardRules::EMPTY
};
