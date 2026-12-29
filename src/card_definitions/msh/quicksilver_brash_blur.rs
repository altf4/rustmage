// Direct typed behavior from complete frozen Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red])),
        &[Instruction::PutCountersMixed {
            subject: Subject::Source,
            amounts: &[(CounterKind::PlusOne, 1), (CounterKind::DoubleStrike, 1)],
        }],
    )],
    extras: &CardExtras {
        opening_hand_battlefield: true,
        power_up_abilities: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
