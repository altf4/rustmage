pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            max_mana: 3,
            ..ObjectTarget::ANY
        })),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
