// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(2), Instruction::discard(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfAttacks,
                guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
            },
            &[
                Instruction::may(1),
                Instruction::create_tokens(Card(5334), 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
