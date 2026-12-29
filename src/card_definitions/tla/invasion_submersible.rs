// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                other: true,
                nonland: true,
                ..ObjectTarget::ANY
            }),
        ),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(3)),
            &[
                Instruction::WaterbendCost(3),
                Instruction::animate(
                    Subject::Source,
                    &AnimationSpec {
                        artifact: true,
                        creature_types: AnimationCreatureTypes::Unchanged,
                        base: None,
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::Permanent,
                    },
                ),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 3),
            ],
        )
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        vehicle_stats: Some(Stats {
            power: 0,
            toughness: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
