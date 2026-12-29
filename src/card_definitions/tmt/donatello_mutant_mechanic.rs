// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: ARTIFACT_KIND,
            relation: CastRelation::You,
            counters: DepartureCounters::Any,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::up_to(1, TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
        program: &[Instruction::PutSavedCounters {
            from: TriggerObject::Event,
            subject: Subject::Targets,
        }],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::your_permanent(ARTIFACT_KIND)),
            &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::AnimateNoncreatureTargets(AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Robot"]),
                    base: Some((0, 0)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                }),
            ],
        )
    }],
    ..CardRules::EMPTY
};
