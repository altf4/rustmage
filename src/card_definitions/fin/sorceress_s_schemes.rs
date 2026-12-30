// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::in_your_graveyard(INSTANT_OR_SORCERY),
            TargetRule::OwnedExileWithFlashback,
        ])),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 1)),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
