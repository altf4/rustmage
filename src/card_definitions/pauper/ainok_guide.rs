pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Put a +1/+1 counter on this creature.",
                targets: TargetPlan::NONE,
                program: &[Instruction::put_counters(
                    Subject::Source,
                    CounterKind::PlusOne,
                    1,
                )],
            },
            SpellMode {
                text: "Search your library for a basic land card, reveal it, then shuffle and put that card on top.",
                targets: TargetPlan::NONE,
                program: &[Instruction::search(SearchSpec {
                    filter: SearchFilter::BasicLand,
                    maximum: 1,
                    destination: SearchDestination::Top,
                    tapped: false,
                    reveal: true,
                })],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
