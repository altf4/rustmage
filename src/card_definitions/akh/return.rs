// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[
            Instruction::ExileGraveTargets,
            Instruction::create_tokens(Card::from_catalogue_id(5258), 1),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17643)),
        aftermath: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
