pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseGrantKeywords {
            subject: Subject::Source,
            choices: &[Keywords::FLYING, Keywords::LIFELINK],
        }],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [1, 0, 1, 0, 0, 0],
                generic: 1,
            },
            ManaCost {
                colored: [2, 0, 0, 0, 0, 0],
                generic: 1,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
