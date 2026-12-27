pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[
            Instruction::Destroy,
            Instruction::DamagePlayerCreaturesWithKeyword {
                players: PlayerSet::Opponent,
                keyword: Keywords::FLYING,
                amount: AmountValue::Fixed(1),
            },
        ],
    ),
    ..CardRules::EMPTY
};
