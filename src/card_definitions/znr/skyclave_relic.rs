pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::INDESTRUCTIBLE,
    extras: &CardExtras {
        kicker_cost: Some(generic(3)),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[Instruction::CreateCopyToken {
            players: PlayerSet::Controller,
            subject: Subject::Source,
            amount: AmountValue::Fixed(2),
            tapped: true,
            exceptions: CopyExceptions::NONE,
        }],
    )],
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    ..CardRules::EMPTY
};
