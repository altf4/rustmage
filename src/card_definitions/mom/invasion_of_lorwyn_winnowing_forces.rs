pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::OPPOSING_CREATURE,
                predicate: &TargetPredicate::WithoutSubtype("Elf"),
            },
            predicate: &TargetPredicate::PowerAtMostStat(StatValue::CONTROLLER_LANDS),
        }),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
