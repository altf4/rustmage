pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost {
                    generic: 1,
                    colored: [0, 0, 0, 0, 0, 1],
                })],
                3,
            ),
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
        ],
    }],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
