pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 0,
                other: true,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 2,
        }),
        program: &[Instruction::PutCountersScaled {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: AmountValue::Divided {
                value: &AmountValue::ManaSpentOfColor(ChoiceColor::White),
                divisor: std::num::NonZeroU16::new(2).unwrap(),
            },
        }],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::CastPayment(EntryPaymentCount::PerColorPair {
                color: ChoiceColor::Green,
                counters: 3,
            }),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
