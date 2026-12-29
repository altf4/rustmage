// Direct typed behavior; full Oracle and pinned XMage dependencies reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
        Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
        Instruction::draw(1),
        Instruction::gain_life(2),
    ])],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
