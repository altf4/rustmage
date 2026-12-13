pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensThenCounters {
            token: Card::from_catalogue_id(5347),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::Stat(StatValue::ControllerHandSize),
        }],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 0,
                colored: [0, 3, 0, 0, 1, 0],
            },
            ManaCost {
                generic: 0,
                colored: [0, 2, 0, 0, 2, 0],
            },
            ManaCost {
                generic: 0,
                colored: [0, 1, 0, 0, 3, 0],
            },
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 0, 4, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
