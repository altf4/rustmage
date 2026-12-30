pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::opposing_permanent(
            CREATURE_KIND | ARTIFACT_KIND,
        )),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::IfAmountAtLeast {
                value: AmountValue::SnowManaSpent,
                minimum: 1,
                skip: 1,
            },
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
