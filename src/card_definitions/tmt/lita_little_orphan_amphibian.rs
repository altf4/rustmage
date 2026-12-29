// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Put a +1/+1 counter on Lita",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::put_counters(
                        Subject::Source,
                        CounterKind::PlusOne,
                        1,
                    )],
                },
                SpellMode {
                    text: "Create a Food token",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::create_tokens(Card(5246), 1)],
                },
                SpellMode {
                    text: "Scry 1",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::scry(1)],
                },
            ],
            selection: ModeSelection::OncePerTurn,
        }],
    }],
    ..CardRules::EMPTY
};
