const SHRINES: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Shrine"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayMana {
                    cost: generic(1),
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::Mill(
                PlayerSet::Targeted,
                MillAmount::Amount(AmountValue::Stat(SHRINES)),
            )],
        },
    ],
    ..CardRules::EMPTY
};
