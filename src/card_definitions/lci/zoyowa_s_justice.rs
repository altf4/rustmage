pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: 1 | 16,
            min_mana: 1,
            ..ObjectTarget::ANY
        })),
        &[Instruction::ShuffleTargetThenDiscover],
    ),
    ..CardRules::EMPTY
};
