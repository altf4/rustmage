// Directly authored from the paired Oracle and pinned XMage sources.
const UP_TO_ONE_NONLAND: TargetPlan = TargetPlan::up_to(1, TargetRule::NONLAND_PERMANENT);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 9),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: UP_TO_ONE_NONLAND,
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: UP_TO_ONE_NONLAND,
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 4 },
            targets: TargetPlan::NONE,
            program: &[Instruction::DamagePlayers(
                PlayerSet::Opponent,
                AmountValue::Stat(StatValue::TotalManaValue(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: true,
                    cards_only: false,
                })),
            )],
        },
    ],
    ..CardRules::EMPTY
};
