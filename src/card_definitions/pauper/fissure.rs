pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(3)), &[Instruction::DESTROY_WITHOUT_REGENERATION]),
    ..CardRules::EMPTY
};
