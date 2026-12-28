// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 4 | 8,
            excluded: 0,
        }),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: true,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17503)),
        aftermath: true,

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
