pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            TargetRule::Creature,
            TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Subtype("Vehicle"),
            },
        ])),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            power: 2,
            toughness: 0,
        }],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::Crew { minimum: 1 }],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    keywords: Keywords::FLASH,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
