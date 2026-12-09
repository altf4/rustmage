pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 112,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ReturnToBattlefield,
            Instruction::CreateTokens {
                token: Card(6972),
                amount: 1,
                tapped: true,
            },
        ],
    ),

    ..CardRules::EMPTY
};
