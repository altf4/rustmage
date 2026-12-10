pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DrawScaled(
            PlayerSet::Controller,
            AmountValue::ChosenX,
        )],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        self_cast_timing: Some(SelfCastTiming::AsThoughFlashAtMostX(3)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
