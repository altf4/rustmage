// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::Scry(3)]),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17500)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
