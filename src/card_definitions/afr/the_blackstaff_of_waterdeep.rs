pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
            },
            one(TargetRule::Filtered {
                base: &TargetRule::Object(ObjectTarget {
                    kinds: ARTIFACT_KIND,
                    other: true,
                    ..ObjectTarget::YOURS
                }),
                predicate: &TargetPredicate::Nontoken,
            }),
            &[Instruction::AnimateArtifactTargetsWhileSourceTapped { base: (4, 4) }],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaySkipOwnUntap],
    }],
    ..CardRules::EMPTY
};
