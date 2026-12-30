pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::ANY, 1),
        ],
    ),
    ..CardRules::EMPTY
};
