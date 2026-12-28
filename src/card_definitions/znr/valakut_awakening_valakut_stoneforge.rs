pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::BottomHandRememberCount,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(0),
                optional_skip: None,
            },
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Sum(&[AmountValue::MovedCount, AmountValue::Fixed(1)]),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
