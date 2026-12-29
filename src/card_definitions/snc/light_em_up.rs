// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[Instruction::damage(2)],
    ),
    extras: &CardExtras {
        casualty: Some(CasualtySpec::Fixed(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
