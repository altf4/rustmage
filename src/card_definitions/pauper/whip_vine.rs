pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
            predicate: &TargetPredicate::BlockedBySource,
        }),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventTargetControllerUntapWhileSourceTapped,
        ],
    )],
    keywords: Keywords::DEFENDER.union(Keywords::REACH),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaySkipOwnUntap],
    }],
    ..CardRules::EMPTY
};
