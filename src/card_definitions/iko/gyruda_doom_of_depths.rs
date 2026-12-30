use crate::engine::ManaValueParity;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Each, 4),
        Instruction::SelectMilled(MilledSelectionSpec {
            filter: MilledFilter::CreatureOfParityAnyOwner(ManaValueParity::Even),
            count: MilledCount::Range {
                minimum: 1,
                maximum: 1,
            },
            destination: MilledDestination::Battlefield,
        }),
    ])],
    extras: &CardExtras {
        companion: Some(CompanionCondition::EvenManaValues),
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(4, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
