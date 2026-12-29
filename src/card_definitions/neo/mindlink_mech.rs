pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::crew::<1>()],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesCrewed {
            first_each_turn: true,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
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
