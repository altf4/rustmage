pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::ChooseNonartifactNonlandCardName,
            Instruction::ExileAnyNumberTargetNamedCardsAndReplaceHand,
        ],
    ),
    ..CardRules::EMPTY
};
