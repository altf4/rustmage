pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(LAND_KIND | ARTIFACT_KIND)),
        &[
            Instruction::DestroyCounted {
                kinds: ARTIFACT_KIND,
            },
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(5302),
                amount: AmountValue::MovedCount,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
