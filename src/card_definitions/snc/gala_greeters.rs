pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Put a +1/+1 counter on this creature",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::put_counters(
                        Subject::Source,
                        CounterKind::PlusOne,
                        1,
                    )],
                },
                SpellMode {
                    text: "Create a tapped Treasure",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::create_tapped_tokens(Card(5302), 1)],
                },
                SpellMode {
                    text: "Gain 2 life",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::gain_life(2)],
                },
            ],
            selection: ModeSelection::OncePerTurn,
        }],
    }],
    ..CardRules::EMPTY
};
