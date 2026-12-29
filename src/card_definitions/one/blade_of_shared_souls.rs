pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::JobSelect { token: Card(6678) }]),
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesAttachedToCreature,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::OtherThanAttachmentEventRecipient,
            }),
            program: &[
                Instruction::may_if(OptionalCondition::AttachmentEventLive, 1),
                Instruction::CopyTargetUntilAttachmentEnds,
            ],
        },
    ],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
