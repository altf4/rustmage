pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            power: 1,
            toughness: 0,
        }],
    }],
    keywords: Keywords::FIRST_STRIKE,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 1,
                colored: [1, 0, 0, 1, 0, 0],
            },
            ManaCost {
                generic: 1,
                colored: [0, 0, 0, 2, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
