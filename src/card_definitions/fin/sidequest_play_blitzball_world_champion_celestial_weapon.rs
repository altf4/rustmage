// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::grow(Subject::Targets, 2, 0)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::AnyPlayerCombatDamageAtLeast(6),
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::EndCombat,
                    relation: CastRelation::You,
                },
            },
            &[
                Instruction::TransformSource,
                Instruction::AttachSourceToControlledCreature,
            ],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
