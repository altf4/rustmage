pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            max_mana: 2,
            ..ObjectTarget::OPPONENTS
        })),
        &[Instruction::ExileTargetCreatureAndMatchingCardsFromController],
    ),
    ..CardRules::EMPTY
};
