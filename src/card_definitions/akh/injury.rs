// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::PLAYER,
                object(PLANESWALKER_KIND),
            ])),
        ]),
        &[Instruction::DamageByGroup { first: 2, other: 2 }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17629)),
        aftermath: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
