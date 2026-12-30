pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[Instruction::Modal {
            modes: &[
                SpellMode::untargeted(
                    "Put a +1/+1 counter on this creature",
                    &[Instruction::put_counters(
                        Subject::Source,
                        CounterKind::PlusOne,
                        1,
                    )],
                ),
                SpellMode::untargeted(
                    "Create a tapped Treasure",
                    &[Instruction::create_tapped_tokens(Card(5302), 1)],
                ),
                SpellMode::untargeted("Gain 2 life", &[Instruction::gain_life(2)]),
            ],
            selection: ModeSelection::OncePerTurn,
        }],
    )],
    ..CardRules::EMPTY
};
