pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, object(0)),
        &[
            Instruction::TargetsExactlyX,
            Instruction::CreateCopiesOfEachTarget(AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
