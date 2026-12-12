pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::Crew { minimum: 1 }],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesCrewed {
            first_each_turn: true,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Nonlegendary,
            },
            predicate: &TargetPredicate::CrewedSourceThisTurn,
        }),
        program: &[Instruction::CopyTargetOntoSourceUntilEnd(&CopyExceptions {
            artifact: true,
            vehicle: true,
            base: Some((4, 3)),
            add_keywords: Keywords::FLYING,
            ..CopyExceptions::NONE
        })],
    }],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
