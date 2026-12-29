// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5246), 1)],
        },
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
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0; 6],
            generic: 10,
            alternatives: &[],
            additional: None,
            mana_component: true,
            tap: true,
            sacrifice: true,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(15)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
