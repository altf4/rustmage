// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Counter target activated or triggered ability.",
                targets: one(TargetRule::ABILITY),
                program: &[Instruction::Counter],
            },
            SpellMode {
                text: "Tap up to one target artifact or creature. Put a stun counter on it.",
                targets: TargetPlan::up_to(
                    1,
                    TargetRule::Union(&[TargetRule::CREATURE, TargetRule::ARTIFACT]),
                ),
                program: &[
                    Instruction::Tap(Subject::Targets),
                    Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
