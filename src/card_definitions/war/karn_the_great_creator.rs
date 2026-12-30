pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OpponentActivatedPermanentKindsProhibited(ARTIFACT_KIND),
        ],
    }],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::ARTIFACT,
                    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
                },
            ),
            &[Instruction::AnimateTargetsWithManaValueBaseUntilNextTurn],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::ChooseOwnedExiledOrOutsideCardToHand(
                SearchFilter::Artifact,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
