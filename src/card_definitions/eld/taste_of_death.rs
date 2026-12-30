pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 3),
            Instruction::create_tokens(Card(5246), 3),
        ],
    ),
    ..CardRules::EMPTY
};
