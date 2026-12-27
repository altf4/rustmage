pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::NONE),
        &[Instruction::Draw(PlayerSet::Controller, 2)],
    ),
    ..CardRules::EMPTY
};
