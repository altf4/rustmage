// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(1)),
        &[
            Instruction::Counter,
            Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
        ],
    ),
    ..CardRules::EMPTY
};
