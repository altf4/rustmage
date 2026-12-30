// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[Instruction::Modal {
            modes: &[
                SpellMode::untargeted(
                    "Put a +1/+1 counter on Lita",
                    &[Instruction::put_counters(
                        Subject::Source,
                        CounterKind::PlusOne,
                        1,
                    )],
                ),
                SpellMode::untargeted(
                    "Create a Food token",
                    &[Instruction::create_tokens(Card(5246), 1)],
                ),
                SpellMode::untargeted("Scry 1", &[Instruction::scry(1)]),
            ],
            selection: ModeSelection::OncePerTurn,
        }],
    )],
    ..CardRules::EMPTY
};
