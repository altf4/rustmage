pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    enters: Counters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::PutSavedCounters {
                from: TriggerObject::Source,
                subject: Subject::Targets,
            },
            Instruction::AttachPriorSourceEquipment { recipient: 0 },
        ],
    )],
    ..CardRules::EMPTY
};
