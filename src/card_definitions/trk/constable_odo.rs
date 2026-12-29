// Pinned Oracle and complete XMage class: stun or two Clue tokens.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Tap target creature an opponent controls. Put two stun counters on it.",
                targets: one(TargetRule::OPPOSING_CREATURE),
                program: &[
                    Instruction::Tap,
                    Instruction::put_counters(Subject::Targets, CounterKind::Stun, 2),
                ],
            },
            SpellMode {
                text: "Investigate twice.",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tokens(Card(5296), 2)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
