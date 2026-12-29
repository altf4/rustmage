// Direct Oracle behavior; the cast ordinal includes spells cast before entry.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(
                1,
                TargetRule::Object(ObjectTarget {
                    other: true,
                    nonland: true,
                    ..ObjectTarget::ANY
                }),
            ),
            program: &[Instruction::OwnerLibrary],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::NonCreatureOrdinal(1),
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::EnsureJaceToken,
                Instruction::EmpowerJace(AmountValue::Fixed(1)),
            ],
        },
    ],
    ..CardRules::EMPTY
};
