pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            min_mana: 4,
            ..ObjectTarget::ANY
        })),
        &[Instruction::EXILE],
    ),
    ..CardRules::EMPTY
};
