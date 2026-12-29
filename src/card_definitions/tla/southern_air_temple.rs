// Direct typed behavior from the pinned Oracle and XMage sources.
const CREATURES: BattlefieldFilter = BattlefieldFilter::YOUR_CREATURE;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                &[CREATURES],
                BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Stat(StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: Some("Shrine"),
                        basic: false,
                        other: false,
                        cards_only: false,
                    })),
                },
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::OtherSubtypeEntersYou("Shrine"),
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                &[CREATURES],
                BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                },
            )],
        },
    ],
    ..CardRules::EMPTY
};
