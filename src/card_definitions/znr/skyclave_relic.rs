pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::INDESTRUCTIBLE,
    extras: &CardExtras {
        kicker_cost: Some(generic(3)),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[Instruction::CreateTappedCopyToken {
            subject: Subject::Source,
            amount: 2,
        }],
    )],
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    ..CardRules::EMPTY
};
