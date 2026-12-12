pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::Destroy,
            Instruction::LoseLife(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
