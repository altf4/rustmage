pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(2, TargetPlan::NONE, &Instruction::may_discard_to_draw(1, 1)),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::Union(&[
                TargetRule::ENCHANTMENT,
                TargetRule::Object(ObjectTarget {
                    kinds: ARTIFACT_KIND | CREATURE_KIND,
                    tapped: true,
                    ..ObjectTarget::ANY
                }),
            ])),
            &[Instruction::EXILE],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::CaptureSearchResult,
                Instruction::search(SearchSpec::to_battlefield(
                    SearchFilter::Kinds(ARTIFACT_KIND | CREATURE_KIND),
                    1,
                    false,
                )),
                Instruction::GrantEntryResultKeywords {
                    keywords: Keywords::HASTE,
                    permanent: true,
                },
                Instruction::ScheduleStepWithEntryResult {
                    step: TriggerStep::End,
                    relation: CastRelation::Any,
                    ability: 0,
                },
            ],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
    )],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
