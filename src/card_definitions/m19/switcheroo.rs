pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::exactly(2, TargetRule::CREATURE),
        &[Instruction::ExchangeControlTargets],
    ),
    ..CardRules::EMPTY
};
