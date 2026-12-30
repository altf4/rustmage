pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[
            Instruction::DESTROY,
            Instruction::MayPutHandLand {
                tapped: false,
                skip: 0,
            },
        ],
    ),
    ..CardRules::EMPTY
};
