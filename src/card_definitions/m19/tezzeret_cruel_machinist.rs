pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(ActivationCost::loyalty(1), &[Instruction::draw(1)])
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(0),
                one(TargetRule::your_permanent(ARTIFACT_KIND)),
                &[Instruction::AnimateTargetsUntilNextTurn {
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: (5, 5),
                    keywords: Keywords::NONE,
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-7),
                &[Instruction::DeployHandFaceDownArtifacts],
            )
        },
    ],
    ..CardRules::EMPTY
};
