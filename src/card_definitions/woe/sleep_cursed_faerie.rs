pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::ward::<2>()],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        &[Instruction::Untap(Subject::Source)],
    )],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 3,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Always,
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
