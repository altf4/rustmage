// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfLeaves,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Create a Food token.",
                &[Instruction::create_tokens(Card::from_catalogue_id(5246), 1)],
            ),
            SpellMode {
                text: "Put a +1/+1 counter on target creature you control.",
                targets: one(TargetRule::YOUR_CREATURE),
                program: &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            },
            SpellMode::untargeted("Scry 2.", &[Instruction::scry(2)]),
        ])],
    )],
    ..CardRules::EMPTY
};
