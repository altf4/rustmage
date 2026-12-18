pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::Creature),
            program: &[Instruction::GainControlTargetsUntilSourceLeaves],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::RequireOpposingAttacksUntilNextTurn],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::PermanentsDealPowerDamageToThemselves(&[
                BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: Some(true),
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                },
            ])],
        },
    ],
    ..CardRules::EMPTY
};
