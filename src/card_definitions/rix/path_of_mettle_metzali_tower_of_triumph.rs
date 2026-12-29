// Direct typed behavior from the paired Oracle and pinned XMage sources.
const QUALIFYING: Keywords = Keywords::FIRST_STRIKE
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::VIGILANCE)
    .union(Keywords::HASTE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    without: QUALIFYING,
                    ..BattlefieldFilter::CREATURE
                }]),
                AmountValue::Fixed(1),
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureWithAnyKeywordAttackDeclarationAtLeast {
                keywords: QUALIFYING,
                minimum: 2,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::TransformSource],
        },
    ],
    ..CardRules::EMPTY
};
