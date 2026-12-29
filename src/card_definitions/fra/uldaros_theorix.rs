// Oracle and official release notes supply this definition; XMage class is absent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCast,
        targets: TargetPlan::up_to(
            16,
            TargetRule::Grouped {
                base: &TargetRule::Object(ObjectTarget {
                    nonland: true,
                    ..ObjectTarget::YOUR_GRAVEYARD
                }),
                constraint: TargetGroupConstraint::DistinctCardTypeSlots,
            },
        ),
        program: &[Instruction::ExileTargetsCopyFreeWithBudget { mana_value: 6 }],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
