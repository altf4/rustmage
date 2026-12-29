// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CounterPlacedByYou {
            kind: CounterKind::PlusOne,
            filter: CountFilter::controlled(CREATURE_KIND),
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Supply,
            1,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Supply), 1)),
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
