// Complete printed Power-up behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            alternatives: &[
                ManaCost::with_symbols(5, &[ChoiceColor::Red, ChoiceColor::Green]),
                ManaCost::with_symbols(5, &[ChoiceColor::Red; 2]),
            ],
            ..ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green; 2]))
        },
        TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::FightSource,
        ],
    )],
    extras: &CardExtras {
        power_up_abilities: &[0],
        cost_alternatives: &[ManaCost::with_symbols(3, &[ChoiceColor::Red])],
        power_up_mana_cost_alternatives: &[ManaCost::with_symbols(3, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
