pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::permanent(
            ARTIFACT_KIND | ENCHANTMENT_KIND | LAND_KIND,
            TargetRelation::Any,
        )),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
