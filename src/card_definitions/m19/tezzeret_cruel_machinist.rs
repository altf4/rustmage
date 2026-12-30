pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(1, TargetPlan::NONE, &[Instruction::draw(1)]),
        ActivatedAbility::loyalty(
            0,
            one(TargetRule::your_permanent(ARTIFACT_KIND)),
            &[Instruction::AnimateTargetsUntilNextTurn {
                creature_types: AnimationCreatureTypes::Unchanged,
                base: (5, 5),
                keywords: Keywords::NONE,
            }],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::DeployHandFaceDownArtifacts],
        ),
    ],
    ..CardRules::EMPTY
};
