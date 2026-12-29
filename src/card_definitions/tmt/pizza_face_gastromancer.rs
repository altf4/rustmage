// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5246), 1)]),
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::PermanentLeftBattlefieldThisTurn,
                event: &TriggerCondition::YOUR_END_STEP,
            },
            targets: TargetPlan::up_to(
                1,
                TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    other: true,
                    ..ObjectTarget::ANY
                }),
            ),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::AnimateNoncreatureTargets(AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Mutant"]),
                    base: Some((0, 0)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                }),
            ],
        },
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(10))
        },
        &[Instruction::gain_life(15)],
    )],
    ..CardRules::EMPTY
};
