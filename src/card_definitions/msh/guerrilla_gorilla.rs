pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::ZERO.with_self_sacrifice(),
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
