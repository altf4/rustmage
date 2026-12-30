// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksOrBlocks,
        &[
            Instruction::may_discard(1, 1),
            Instruction::Skip(1),
            Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::ANY, 1),
        ],
    )],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(1, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
