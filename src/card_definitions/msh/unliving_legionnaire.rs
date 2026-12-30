// Complete printed Power-up behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black; 2])),
        TargetPlan::up_to(1, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
        ],
    )],
    extras: &CardExtras {
        power_up_abilities: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
