pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::draw(3),
            Instruction::Discard {
                players: PlayerSet::Controller,
                amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
                remember: Some(DiscardResult::ManaValue),
            },
            Instruction::damage_amount(AmountValue::PaidDiscardManaValue),
        ],
    ),
    ..CardRules::EMPTY
};
