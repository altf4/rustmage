// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::in_your_graveyard(INSTANT_OR_SORCERY),
            TargetRule::OwnedExileWithFlashback,
        ])),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 1, 0, 0])),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
