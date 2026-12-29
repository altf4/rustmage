pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            min_mana: 1,
            max_mana: 1,
            ..ObjectTarget::ANY
        })),
        &[Instruction::Exile],
    ),
    ..CardRules::EMPTY
};
