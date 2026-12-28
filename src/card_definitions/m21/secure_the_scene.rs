pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::Exile,
            Instruction::CreateTokens {
                players: PlayerSet::TargetController,
                token: Card(5318),
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
