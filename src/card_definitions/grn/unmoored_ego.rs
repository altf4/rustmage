pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::ChooseCardName { nonland: false },
            Instruction::ExileTargetNamedCardsAndReplaceHand { maximum: 4 },
        ],
    ),
    ..CardRules::EMPTY
};
