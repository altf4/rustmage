// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 5,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[
        TriggeredAbility::enters(&[Instruction::RevealHandSubtypeThenReflexive {
            subtype: "Dragon",
            ability: 1,
        }]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Any,
                predicate: &TargetPredicate::OtherThanSource,
            }),
            program: &[Instruction::damage_amount(AmountValue::Sum(&[
                AmountValue::Fixed(2),
                AmountValue::ReflexiveSubjectCount,
            ]))],
        },
    ],
    ..CardRules::EMPTY
};
