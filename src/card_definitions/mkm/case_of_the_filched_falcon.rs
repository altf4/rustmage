// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5296), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_END_STEP,
                guard: StepGuard::SourceUnsolved(&StepGuard::at_least(
                    StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                    3,
                )),
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::SolveSource],
        },
    ],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::SourceSolved,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 2,
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::ARTIFACT,
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        program: &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
            Instruction::AnimateTargets(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Bird"]),
                base: Some((0, 0)),
                keywords: Keywords::FLYING,
                duration: AnimationDuration::Permanent,
            }),
        ],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
