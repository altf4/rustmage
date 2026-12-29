const BLUE: AmountValue = AmountValue::Divided {
    value: &AmountValue::ManaSpentOfColor(ChoiceColor::Blue),
    divisor: printed_nonzero!(2),
};
const BLACK: AmountValue = AmountValue::Divided {
    value: &AmountValue::ManaSpentOfColor(ChoiceColor::Black),
    divisor: printed_nonzero!(2),
};
const RED: AmountValue = AmountValue::Divided {
    value: &AmountValue::ManaSpentOfColor(ChoiceColor::Red),
    divisor: printed_nonzero!(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Draw(PlayerSet::Controller, BLUE)]),
        TriggeredAbility::enters(&[Instruction::discard_from(PlayerSet::Opponent, BLACK)]),
        TriggeredAbility::enters(&[
            Instruction::Grow {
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
        ]),
    ],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
