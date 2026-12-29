// Direct typed behavior from the complete Oracle body and pinned XMage sources.
const BLINK_TARGET: TargetPlan =
    TargetPlan::up_to(1, TargetRule::your_permanent(CREATURE_KIND | LAND_KIND));
const BLINK: &[Instruction] = &[Instruction::BlinkUntilEndStep { under_owner: true }];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: BLINK_TARGET,
            program: BLINK,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: BLINK_TARGET,
            program: BLINK,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: BLINK_TARGET,
            program: BLINK,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 4 },
            targets: BLINK_TARGET,
            program: BLINK,
        },
    ],
    ..CardRules::EMPTY
};
