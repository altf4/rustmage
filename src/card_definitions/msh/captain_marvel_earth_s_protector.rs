// Complete printed behavior; keyword counters use shared layer-six chronology.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLASH
        .union(Keywords::FLYING)
        .union(Keywords::LIFELINK),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::White; 2])),
        &[Instruction::PutCountersMixed {
            subject: Subject::Source,
            amounts: &[(CounterKind::PlusOne, 1), (CounterKind::Indestructible, 1)],
        }],
    )],
    extras: &CardExtras {
        power_up_abilities: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
