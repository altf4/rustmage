pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::DestroyWithoutRegeneration,
            Instruction::CreateTokensFor {
                players: PlayerSet::TargetController,
                token: Card::from_catalogue_id(5342),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
