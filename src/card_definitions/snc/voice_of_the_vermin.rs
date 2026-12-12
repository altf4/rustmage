pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::SetBaseStats {
            subject: Subject::Targets,
            power: Some(4),
            toughness: Some(4),
        }],
    }],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Shield, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
