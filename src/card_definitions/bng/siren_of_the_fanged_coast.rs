pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        tribute: Some(3),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersTributeUnpaid,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::GainControl {
            subject: Subject::Targets,
            controller: PlayerSet::Controller,
        }],
    }],
    ..CardRules::EMPTY
};
