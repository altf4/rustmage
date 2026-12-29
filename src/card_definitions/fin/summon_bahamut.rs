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
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::draw(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[Instruction::DamagePlayers(
                PlayerSet::Opponent,
                AmountValue::Stat(StatValue::TotalManaValue(CountFilter {
                    other: true,
                    ..CountFilter::controlled(0)
                })),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
