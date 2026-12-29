pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        &[Instruction::TopLibrary],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(194)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
