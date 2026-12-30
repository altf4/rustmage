pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::ChooseNonbasicCardName,
            Instruction::ExileTargetNamedCardsCreateHandExileTokens(Card(5258)),
        ],
    ),
    ..CardRules::EMPTY
};
