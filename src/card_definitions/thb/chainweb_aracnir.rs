pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        program: &[Instruction::damage_amount(AmountValue::SourcePower)],
    }],
    extras: &CardExtras {
        escape_cost: Some((ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]), 4)),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::IfEscaped {
                escaped: 3,
                otherwise: 0,
            },
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
