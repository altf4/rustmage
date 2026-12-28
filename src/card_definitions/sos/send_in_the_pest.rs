// Direct typed Oracle behavior; full XMage source pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Discard(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::create_tokens(Card(5348), 1),
        ],
    ),
    ..CardRules::EMPTY
};
