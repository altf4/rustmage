pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | ENCHANTMENT_KIND)),
        &[Instruction::DESTROY, Instruction::lose_life(2)],
    ),
    ..CardRules::EMPTY
};
