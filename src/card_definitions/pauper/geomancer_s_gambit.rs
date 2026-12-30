pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[
            Instruction::DESTROY,
            Instruction::may_for(PlayerSet::TargetController, 1),
            Instruction::SearchFor {
                player: PlayerSet::TargetController,
                required: false,
                spec: SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, false),
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
