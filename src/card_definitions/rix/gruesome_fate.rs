pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
        )],
    ),
    ..CardRules::EMPTY
};
