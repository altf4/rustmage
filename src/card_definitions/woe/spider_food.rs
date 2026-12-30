pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            1,
            TargetRule::Union(&[
                TargetRule::ARTIFACT_OR_ENCHANTMENT,
                TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Keyword(Keywords::FLYING),
                },
            ]),
        ),
        &[
            Instruction::DESTROY,
            Instruction::create_tokens(Card(5246), 1),
        ],
    ),
    ..CardRules::EMPTY
};
