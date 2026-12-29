// Whole Oracle: generic artifact contributions, tapped entry and real colorless mana.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    extras: &CardExtras {
        has_improvise: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::colorless(3),
    )])],
    ..CardRules::EMPTY
};
