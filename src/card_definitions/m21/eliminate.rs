pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: 1 | PLANESWALKER_KIND,
            max_mana: 3,
            ..ObjectTarget::ANY
        })),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
