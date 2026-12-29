pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::JobSelect { token: Card(6678) }],
        },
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
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
    }],
    ..CardRules::EMPTY
};
