pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            max_mana: 2,
            ..ObjectTarget::OPPONENTS
        })),
        &[Instruction::ExileTargetCreatureAndMatchingCardsFromController],
    ),
    ..CardRules::EMPTY
};
