pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(32)), &[Instruction::Destroy]),
    ..CardRules::EMPTY
};
