pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Put two +1/+1 counters on this creature.",
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                2,
            )],
        ),
        SpellMode {
            text: "Put target exiled card with warp on the bottom of its owner's library.",
            targets: one(TargetRule::ExileWithWarp),
            program: &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
        },
    ])])],
    ..CardRules::EMPTY
};
