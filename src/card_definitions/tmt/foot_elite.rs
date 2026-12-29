pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            },
        ],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
