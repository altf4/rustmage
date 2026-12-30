pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::Single(TargetSpec {
                min: 0,
                ..TargetSpec::one(TargetRule::CREATURE)
            }),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::AddArtifactToTargets,
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::DestroyCreaturesWithoutKinds(ARTIFACT_KIND)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ExileGraveyard(PlayerSet::Opponent)],
        ),
    ],
    ..CardRules::EMPTY
};
