// Direct typed behavior from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
            targets: one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::PLANESWALKER,
            ])),
            program: &[Instruction::damage(1)],
        },
        TriggeredAbility::DELAYED_SPELL_COPY,
    ],
    activated: &[
        ActivatedAbility::loyalty(2, TargetPlan::NONE, &[Instruction::scry(1)]),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::CopyNextInstantSorcery { ability: 1 }],
        ),
    ],
    ..CardRules::EMPTY
};
