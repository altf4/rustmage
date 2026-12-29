const SHRINES: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Shrine"),
    ..CountFilter::controlled(0)
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DEATHTOUCH,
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
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::ToughnessAtMostStat(SHRINES),
            }),
            program: &[Instruction::DESTROY],
        },
    ],
    ..CardRules::EMPTY
};
