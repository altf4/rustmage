// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::from_catalogue_id(5296), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_END_STEP,
                guard: StepGuard::SourceUnsolved(&StepGuard::at_least(
                    StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                    3,
                )),
            },
            &[Instruction::SolveSource],
        ),
    ],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::SourceSolved,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue]))
            },
            one(TargetRule::Filtered {
                base: &TargetRule::ARTIFACT,
                predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
            }),
            &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
                Instruction::animate(
                    Subject::Targets,
                    &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Additional(&["Bird"]),
                        base: Some((0, 0)),
                        keywords: Keywords::FLYING,
                        duration: AnimationDuration::Permanent,
                    },
                ),
            ],
        )
    }],
    ..CardRules::EMPTY
};
