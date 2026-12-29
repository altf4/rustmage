pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: one(TargetRule::CreatureOrVehicle(CastRelation::You)),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]))
            },
            one(TargetRule::your_permanent(LAND_KIND)),
            &[
                Instruction::ActivationX,
                Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::ChosenX,
                },
                Instruction::ChangeForm {
                    subject: Subject::Targets,
                    mode: AnimationTypeMode::AddCreature,
                    spec: &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Additional(&["Spirit"]),
                        base: Some((0, 0)),
                        keywords: Keywords::HASTE,
                        duration: AnimationDuration::Permanent,
                    },
                    colors: Some(colors::GREEN),
                    base_size: None,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
