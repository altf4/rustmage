const TREASURE: Card = Card::from_catalogue_id(5302);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::RememberCount(AmountValue::TargetSpellManaValue(0)),
            Instruction::Counter,
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: TREASURE,
                amount: AmountValue::RememberedCount,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
