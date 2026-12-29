pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::Count(CountFilter::graveyard(
                CastRelation::Any,
                CREATURE_KIND,
            ))),
        )],
    ),
    ..CardRules::EMPTY
};
