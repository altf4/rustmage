pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            min_mana: 1,
            ..ObjectTarget::ANY
        })),
        &[Instruction::ShuffleTargetThenDiscover],
    ),
    ..CardRules::EMPTY
};
