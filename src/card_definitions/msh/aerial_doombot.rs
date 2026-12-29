// Direct typed Power-up behavior; full Oracle, XMage and CR702.193 reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue])),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            3,
        )],
    )],
    extras: &CardExtras {
        power_up_abilities: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
