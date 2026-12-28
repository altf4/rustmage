// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DamageCannotBePreventedThisTurn,
            Instruction::DoubleControlledDamageThisTurn,
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17629)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
