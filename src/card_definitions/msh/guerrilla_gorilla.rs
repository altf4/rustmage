pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            one(TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &TargetRule::ARTIFACT,
                    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
                },
                TargetRule::Filtered {
                    base: &TargetRule::ENCHANTMENT,
                    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
                },
            ])),
            &[Instruction::DESTROY],
        )
    }],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
