// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::CreatureCountersPutByYou),
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
