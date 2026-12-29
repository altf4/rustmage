// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfTransforms,
            targets: TargetPlan::NONE,
            program: &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Land,
                1,
                true,
            ))],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandEntersYou,
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                &[BattlefieldFilter {
                    subtype: Some("Bird"),
                    ..BattlefieldFilter::YOURS
                }],
                BattlefieldGroupEffect::Grow {
                    power: 1,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                },
            )],
        },
    ],
    ..CardRules::EMPTY
};
