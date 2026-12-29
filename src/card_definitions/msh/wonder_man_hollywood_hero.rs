// Direct typed Power-up behavior; full Oracle, XMage and CR702.193 reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red; 2])),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            2,
        )],
    )],
    extras: &CardExtras {
        power_up_abilities: &[0],
        power_up_additional_uses: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
