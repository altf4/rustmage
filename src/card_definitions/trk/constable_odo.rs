// Pinned Oracle and complete XMage class: stun or investigate twice.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Tap target creature an opponent controls. Put two stun counters on it.",
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 2),
            ],
        },
        SpellMode::untargeted(
            "Investigate twice.",
            &[Instruction::investigate(Card(5296), 2)],
        ),
    ])])],
    ..CardRules::EMPTY
};
