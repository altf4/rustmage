// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::RevealHandSubtypeThenReflexive {
                subtype: "Dragon",
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Any,
                predicate: &TargetPredicate::OtherThanSource,
            }),
            program: &[Instruction::DamageScaled(AmountValue::Sum(&[
                AmountValue::Fixed(2),
                AmountValue::ReflexiveSubjectCount,
            ]))],
        },
    ],
    ..CardRules::EMPTY
};
