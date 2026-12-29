pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage(AmountValue::Stat(StatValue::Count(
                CountFilter::controlled(CREATURE_KIND),
            ))),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
