pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::create_tokens(Card::from_catalogue_id(8111), 1),
        ],
    ),
    ..CardRules::EMPTY
};
