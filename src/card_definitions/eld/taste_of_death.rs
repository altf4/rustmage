pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::EachPlayerSacrificesCreatures(3),
            Instruction::create_tokens(Card(5246), 3),
        ],
    ),
    ..CardRules::EMPTY
};
