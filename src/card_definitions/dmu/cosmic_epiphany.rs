pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                INSTANT_OR_SORCERY,
            ))),
        )],
    ),
    ..CardRules::EMPTY
};
