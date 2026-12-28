pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::sacrifice(PlayerSet::Targeted, SacrificeFilter::CREATURE, 1),
            Instruction::create_tokens(Card(5531), 1),
        ],
    ),
    ..CardRules::EMPTY
};
