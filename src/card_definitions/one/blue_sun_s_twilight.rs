pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Creature,
            amount: AmountValue::ChosenX,
            maximum: None,
        }),
        &[
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 5,
                skip: 1,
            },
            Instruction::CreateCopyToken {
                subject: Subject::Targets,
                amount: 1,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
