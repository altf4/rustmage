pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[
            Instruction::Discard(PlayerSet::Targeted, 2),
            Instruction::create_tokens(Card::from_catalogue_id(8111), 1),
        ],
    ),
    ..CardRules::EMPTY
};
