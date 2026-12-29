pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: 16,
            max_mana: 3,
            ..ObjectTarget::ANY
        })),
        &[Instruction::DESTROY, Instruction::gain_life(3)],
    ),
    ..CardRules::EMPTY
};
