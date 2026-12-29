// Pinned Oracle and complete XMage class: modal entry choice.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Put a +1/+1 counter on target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        SpellMode::untargeted(
            "Add two mana of any one color.",
            &[Instruction::AddMana(ManaProduction::any_color(2))],
        ),
    ])])],
    ..CardRules::EMPTY
};
