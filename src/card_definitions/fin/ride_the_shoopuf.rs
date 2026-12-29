// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green; 2])),
        &[Instruction::animate(
            Subject::Source,
            &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Beast"]),
                base: Some((7, 7)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            },
        )],
    )],
    ..CardRules::EMPTY
};
