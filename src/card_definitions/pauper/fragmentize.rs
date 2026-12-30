pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: ARTIFACT_KIND | ENCHANTMENT_KIND,
            max_mana: 4,
            ..ObjectTarget::ANY
        })),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
