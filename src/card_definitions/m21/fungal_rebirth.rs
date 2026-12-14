const PERMANENT_IN_YOUR_GRAVEYARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1 | 2 | 16 | 32 | 64 | 256,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(PERMANENT_IN_YOUR_GRAVEYARD),
        &[
            Instruction::ReturnToHand,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CreaturesDiedThisTurn),
                minimum: 1,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(6979),
                amount: 2,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
