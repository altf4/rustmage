pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 1,
        }),
        &[
            Instruction::GrowScaled {
                subject: Subject::Targets,
                amount: AmountValue::ChosenX,
                power: -1,
                toughness: -1,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 5,
                skip: 1,
            },
            Instruction::ChooseGraveyardCreatureReturnTappedAtMost(AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
