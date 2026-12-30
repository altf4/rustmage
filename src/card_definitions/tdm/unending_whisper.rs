// Complete Oracle and pinned XMage: the same draw uses either cast route.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(1)]),
    extras: &CardExtras {
        harmonize_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
