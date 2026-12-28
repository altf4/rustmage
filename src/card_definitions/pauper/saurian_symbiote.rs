pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Put a +1/+1 counter on this creature.",
                targets: TargetPlan::NONE,
                program: &[Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                }],
            },
            SpellMode {
                text: "Create a 1/1 green Saproling creature token.",
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateTokens {
                    token: Card(6979),
                    amount: 1,
                    tapped: false,
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
