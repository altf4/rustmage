pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            },
            Instruction::MayPutTargetPlayersExiledAdventureInGraveyard,
        ],
    ),
    ..CardRules::EMPTY
};
