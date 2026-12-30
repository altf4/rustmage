pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::scry(1),
                Instruction::damage_players(PlayerSet::Opponent, 1),
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::your_permanent(ARTIFACT_KIND | CREATURE_KIND)),
            &[Instruction::CreateTemporaryCopiesOfEachTarget {
                exceptions: CopyExceptions::ARTIFACT,
                keywords: Keywords::HASTE,
                exile_ability: 0,
            }],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::SearchDifferentNames(
                SearchSpec::to_battlefield(SearchFilter::Artifact, 3, false),
            )],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ExileDelayedBattlefieldObjects],
    )],
    ..CardRules::EMPTY
};
