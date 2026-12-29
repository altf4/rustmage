pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            min_mana: 3,
            ..ObjectTarget::ANY
        })),
        &[Instruction::DESTROY, Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};
