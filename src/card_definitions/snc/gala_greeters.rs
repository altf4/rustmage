pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherCreatureEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalOncePerTurn(&[
            SpellMode {
                text: "Put a +1/+1 counter on this creature",
                targets: TargetPlan::NONE,
                program: &[Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                }],
            },
            SpellMode {
                text: "Create a tapped Treasure",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tapped_tokens(Card(5302), 1)],
            },
            SpellMode {
                text: "Gain 2 life",
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
