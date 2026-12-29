pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost::with_symbols(1, &[ChoiceColor::Red]),
            ManaCost::with_symbols(1, &[ChoiceColor::Green]),
        ]),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerLessThanSourcePower,
        }),
        program: &[Instruction::GainControlTargetsWhileSourceControlled],
    }],
    ..CardRules::EMPTY
};
