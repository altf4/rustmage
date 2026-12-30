// Direct typed Power-up behavior; full Oracle, XMage and CR702.193 reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            6,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            5,
        )],
    )],
    extras: &CardExtras {
        power_up_abilities: &[0],
        power_up_other_creature_reduction: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
