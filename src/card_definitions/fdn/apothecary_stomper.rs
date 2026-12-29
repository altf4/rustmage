pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Put two +1/+1 counters on target creature you control.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        },
        SpellMode::untargeted("You gain 4 life.", &[Instruction::gain_life(4)]),
    ])])],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
