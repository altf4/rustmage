const BLUE: AmountValue = AmountValue::Divided {
    value: &AmountValue::ManaSpentOfColor(ChoiceColor::Blue),
    divisor: std::num::NonZeroU16::new(2).unwrap(),
};
const BLACK: AmountValue = AmountValue::Divided {
    value: &AmountValue::ManaSpentOfColor(ChoiceColor::Black),
    divisor: std::num::NonZeroU16::new(2).unwrap(),
};
const RED: AmountValue = AmountValue::Divided {
    value: &AmountValue::ManaSpentOfColor(ChoiceColor::Red),
    divisor: std::num::NonZeroU16::new(2).unwrap(),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::DrawScaled(PlayerSet::Controller, BLUE)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::DiscardScaled(PlayerSet::Opponent, BLACK)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GrowScaled {
                    subject: Subject::Source,
                    amount: RED,
                    power: 1,
                    toughness: 0,
                },
                Instruction::IfAmountAtLeast {
                    value: RED,
                    minimum: 1,
                    skip: 1,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
                },
            ],
        },
    ],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
