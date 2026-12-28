// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Destroy]),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17710)),
        aftermath: true,
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
