pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND | ARTIFACT_KIND)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::create_tokens(Card::from_catalogue_id(6973), 1),
        ],
    ),
    ..CardRules::EMPTY
};
